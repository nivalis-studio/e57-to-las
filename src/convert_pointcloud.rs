use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};

use anyhow::Context;
use e57::{E57Reader, PointCloud};
use rayon::prelude::*;

use crate::convert_point::convert_point;
use crate::las_file::{LasFile, las_header};
use crate::las_transform::PointBounds;
use crate::{Error, LasVersion, Result};

/// Points per batch sent from a decoder to the writer.
pub(crate) const BATCH_SIZE: usize = 4096;
/// Batches the channel holds before decoders block.
///
/// Worst-case points in memory per LAS file: `(CHANNEL_CAPACITY + threads + 1) ×
/// BATCH_SIZE × size_of::<las::Point>()`: the queued batches, one being filled
/// per decoder thread and one being written.
pub(crate) const CHANNEL_CAPACITY: usize = 16;

/// One LAS file to write, and the point clouds its points come from.
pub(crate) struct LasJob<'a> {
    input: &'a Path,
    pointclouds: &'a [PointCloud],
    /// Names the LAS file, and is the index in the E57 file of the first cloud.
    index: usize,
    path: PathBuf,
    header: las::Builder,
}

/// What a [`LasJob`] wrote.
pub(crate) struct LasOutput {
    pub(crate) path: PathBuf,
    pub(crate) points_written: u64,
    pub(crate) points_skipped: u64,
    pub(crate) coarse_scale: bool,
}

impl<'a> LasJob<'a> {
    /// Prepares `<output_dir>/las/<index>.las`. Nothing is written yet.
    ///
    /// Fails if `las_version` cannot store point colors but a cloud declares color.
    pub(crate) fn new(
        input: &'a Path,
        output_dir: &Path,
        index: usize,
        pointclouds: &'a [PointCloud],
        guid: Option<&str>,
        las_version: LasVersion,
    ) -> Result<Self> {
        let has_color = pointclouds.iter().any(PointCloud::has_color);
        if has_color && !las_version.supports_color() {
            return Err(Error::ColorUnsupported {
                version: las_version,
            });
        }
        Ok(Self {
            input,
            pointclouds,
            index,
            path: output_dir.join("las").join(format!("{index}.las")),
            header: las_header(guid, has_color, las_version),
        })
    }

    /// The job that writes one cloud, `index` in the E57 file, to its own LAS file.
    pub(crate) fn station(
        input: &'a Path,
        output_dir: &Path,
        index: usize,
        pointcloud: &'a PointCloud,
        las_version: LasVersion,
    ) -> Result<Self> {
        Self::new(
            input,
            output_dir,
            index,
            std::slice::from_ref(pointcloud),
            pointcloud.guid.as_deref(),
            las_version,
        )
    }

    /// Writes the LAS file.
    ///
    /// The clouds are decoded once if every point fits around the first one at
    /// 1 mm. Otherwise they are scanned for their bounds, then decoded again.
    pub(crate) fn run(self) -> anyhow::Result<LasOutput> {
        if let Some(output) = self.write(None)? {
            return Ok(output);
        }
        let bounds = self.scan_bounds()?;
        self.write(Some(bounds))?
            .context("A point lies outside the bounds of its own file")
    }

    /// Decodes the clouds in parallel on the current rayon pool and streams their
    /// points to a writer thread. Points of different clouds may be interleaved.
    ///
    /// Returns `None`, leaving no file behind, if a point does not fit in the
    /// transform chosen from `bounds` (see [`LasFile::new`]).
    fn write(&self, bounds: Option<PointBounds>) -> anyhow::Result<Option<LasOutput>> {
        let mut file = LasFile::new(self.path.clone(), self.header.clone(), bounds);

        // ponytail: one writer thread encodes every point; parallel encoding plus
        // positioned writes into the file is the next step if it becomes the bottleneck.
        // The writer is a plain OS thread, not a rayon task: the pool may have a single
        // thread, which would deadlock if it blocked on `recv`.
        let (sender, receiver) = sync_channel(CHANNEL_CAPACITY);
        let (skipped, fits) = std::thread::scope(|scope| {
            let writer = std::thread::Builder::new()
                .spawn_scoped(scope, || write_batches(receiver, &mut file))
                .context("Unable to start the LAS writer thread")?;
            // `sender` moves into the closure, so it is dropped when decoding ends
            // (also on error), which lets the writer finish.
            let skipped = self.decode_clouds(
                move |position| self.send_points(position, &sender),
                || 0,
                |a, b| a + b,
            );
            let fits = writer
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("The LAS writer thread panicked")));
            anyhow::Ok((skipped, fits))
        })?;
        let points_skipped = skipped?;
        if !fits? {
            return Ok(None);
        }

        let published = file.commit()?;
        Ok(Some(LasOutput {
            path: self.path.clone(),
            points_written: published.points,
            points_skipped,
            coarse_scale: published.coarse_scale,
        }))
    }

    /// Sends the points of one cloud in batches of [`BATCH_SIZE`], and returns
    /// how many were skipped.
    ///
    /// Stops quietly if the writer hung up: the writer reports why.
    fn send_points(
        &self,
        position: usize,
        sender: &SyncSender<Vec<las::Point>>,
    ) -> anyhow::Result<u64> {
        let mut batch = Vec::with_capacity(BATCH_SIZE);
        let skipped = self.for_each_point(position, |point| {
            batch.push(point);
            if batch.len() == BATCH_SIZE {
                let full = std::mem::replace(&mut batch, Vec::with_capacity(BATCH_SIZE));
                if sender.send(full).is_err() {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        })?;
        let _ = sender.send(batch);
        Ok(skipped)
    }

    fn scan_bounds(&self) -> anyhow::Result<PointBounds> {
        self.decode_clouds(
            |position| {
                let mut bounds = PointBounds::default();
                self.for_each_point(position, |point| {
                    bounds.update(&point);
                    ControlFlow::Continue(())
                })?;
                Ok(bounds)
            },
            PointBounds::default,
            |mut a, b| {
                a.merge(&b);
                a
            },
        )
    }

    /// Runs `decode` on the position of every cloud, in parallel on the current
    /// rayon pool, and combines the results.
    fn decode_clouds<T: Send>(
        &self,
        decode: impl Fn(usize) -> anyhow::Result<T> + Send + Sync,
        identity: impl Fn() -> T + Send + Sync,
        combine: impl Fn(T, T) -> T + Send + Sync,
    ) -> anyhow::Result<T> {
        // Outside a pool, rayon would start its global one, which belongs to the
        // program that calls `convert_pointcloud`.
        if self.pointclouds.len() == 1 {
            return decode(0);
        }
        (0..self.pointclouds.len())
            .into_par_iter()
            .map(decode)
            .try_reduce(identity, |a, b| Ok(combine(a, b)))
    }

    /// Calls `on_point` for every valid point of `pointclouds[position]`, until it
    /// breaks. Returns how many points were skipped because [`convert_point`]
    /// rejected them.
    ///
    /// Opens its own `E57Reader`, so clouds can be read in parallel.
    fn for_each_point(
        &self,
        position: usize,
        mut on_point: impl FnMut(las::Point) -> ControlFlow<()>,
    ) -> anyhow::Result<u64> {
        let mut read = || -> anyhow::Result<u64> {
            let mut reader = E57Reader::from_file(self.input).context("Failed to open e57 file")?;
            let points = reader
                .pointcloud_simple(&self.pointclouds[position])
                .context("Unable to get point cloud iterator")?;

            let mut skipped = 0;
            for point in points {
                match convert_point(point.context("Could not read point")?) {
                    Some(point) => {
                        if on_point(point).is_break() {
                            break;
                        }
                    }
                    None => skipped += 1,
                }
            }
            Ok(skipped)
        };
        read().with_context(|| {
            format!(
                "Error while converting pointcloud {}",
                self.index + position
            )
        })
    }
}

/// Writes every received point until all senders are dropped, or returns
/// `Ok(false)` at the first one that does not fit in `file`.
fn write_batches(receiver: Receiver<Vec<las::Point>>, file: &mut LasFile) -> anyhow::Result<bool> {
    for point in receiver.into_iter().flatten() {
        if !file.write(point)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Converts one point cloud of the E57 file `input_path` to
/// `<output_path>/las/<index>.las`.
///
/// Coordinates are stored with 1 mm precision, or coarser if the points span more
/// than ~4,295 km. The cloud is decoded more than once if a point lies more than
/// ~2,147 km from the first one. The point format has color if the E57 prototype
/// declares color.
///
/// The LAS file appears in the output directory only after every point has been
/// written. A failure removes the partial file.
pub fn convert_pointcloud(
    index: usize,
    pointcloud: &PointCloud,
    input_path: &Path,
    output_path: &Path,
    las_version: &LasVersion,
) -> anyhow::Result<()> {
    LasJob::station(input_path, output_path, index, pointcloud, *las_version)?
        .run()
        .map_err(Error::from)?;
    Ok(())
}
