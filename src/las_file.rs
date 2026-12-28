//! A LAS file that becomes visible only after it has been fully written.
//!
//! Points go to a sibling `*.las.tmp`. [`LasFile::commit`] closes that file and
//! renames it onto the final path. Dropping a [`LasFile`] without committing
//! deletes it, so a failed conversion leaves no `.las` behind.

use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;

use anyhow::{Context, Result};
use uuid::Uuid;

use crate::LasVersion;
use crate::las_transform::{MIN_SCALE, PointBounds};

type LasWriter = las::Writer<BufWriter<File>>;

/// The header of a LAS file, complete except for the coordinate transforms,
/// which [`LasFile`] sets when it opens the file.
pub(crate) fn las_header(
    guid: Option<&str>,
    has_color: bool,
    las_version: LasVersion,
) -> las::Builder {
    let mut header = las::Builder::from(&las_version);
    header.point_format.has_color = has_color;
    header.generating_software = String::from("e57_to_las");
    header.guid = match guid {
        Some(guid) => Uuid::parse_str(&guid.replace('_', "-")).unwrap_or_else(|_| {
            let fallback = Uuid::new_v4();
            eprintln!(
                "Warning: could not parse E57 guid {guid:?} as a UUID, using random guid {fallback} instead"
            );
            fallback
        }),
        None => Uuid::new_v4(),
    };
    header
}

/// What a published LAS file contains.
pub(crate) struct Published {
    pub(crate) points: u64,
    /// Whether an axis needed a scale coarser than 1 mm.
    pub(crate) coarse_scale: bool,
}

pub(crate) struct LasFile {
    final_path: PathBuf,
    temp_path: PathBuf,
    header: las::Builder,
    bounds: Option<PointBounds>,
    writer: Option<LasWriter>,
}

impl LasFile {
    /// Nothing is created on disk before the first point.
    ///
    /// The coordinate transforms are chosen to fit `bounds`, or the first point
    /// if the bounds are not known yet.
    pub(crate) fn new(
        final_path: PathBuf,
        header: las::Builder,
        bounds: Option<PointBounds>,
    ) -> Self {
        Self {
            temp_path: final_path.with_extension("las.tmp"),
            final_path,
            header,
            bounds,
            writer: None,
        }
    }

    /// Writes `point`, with its color added or removed to match the header.
    ///
    /// Returns `Ok(false)`, without writing, if the point lies too far from the
    /// offset to be stored at the file's scale (~2,147 km at 1 mm).
    pub(crate) fn write(&mut self, mut point: las::Point) -> Result<bool> {
        let writer = match self.writer {
            Some(ref mut writer) => writer,
            None => {
                let bounds = self.bounds.unwrap_or_else(|| PointBounds::at(&point));
                let writer = self.open(bounds)?;
                self.writer.insert(writer)
            }
        };

        let t = writer.header().transforms();
        let fits = t.x.inverse(point.x).is_ok()
            && t.y.inverse(point.y).is_ok()
            && t.z.inverse(point.z).is_ok();
        if !fits {
            return Ok(false);
        }

        // `las` rejects a point whose color does not match the point format.
        point.color = self
            .header
            .point_format
            .has_color
            .then(|| point.color.unwrap_or_default());
        writer
            .write_point(point)
            .with_context(|| format!("Unable to write to {}", self.temp_path.display()))?;
        Ok(true)
    }

    /// Moves the finished file onto the final path. A file that received no
    /// point is still published, empty.
    pub(crate) fn commit(mut self) -> Result<Published> {
        let writer = match self.writer.take() {
            Some(writer) => writer,
            None => self.open(self.bounds.unwrap_or_default())?,
        };
        let t = writer.header().transforms();
        let published = Published {
            points: writer.header().number_of_points(),
            coarse_scale: [t.x, t.y, t.z].iter().any(|axis| axis.scale > MIN_SCALE),
        };
        close(writer)?;
        std::fs::rename(&self.temp_path, &self.final_path).with_context(|| {
            format!(
                "Failed to publish LAS file to {}",
                self.final_path.display()
            )
        })?;
        Ok(published)
    }

    fn open(&self, bounds: PointBounds) -> Result<LasWriter> {
        if let Some(dir) = self.temp_path.parent() {
            std::fs::create_dir_all(dir).with_context(|| {
                format!("Couldn't find or create output dir {}.", dir.display())
            })?;
        }
        let mut header = self.header.clone();
        header.transforms = bounds.transforms();
        let header = header.into_header().context("Invalid LAS header")?;
        las::Writer::from_path(&self.temp_path, header)
            .with_context(|| format!("Unable to create {}", self.temp_path.display()))
    }
}

/// Closes `writer`, and forgets it if that fails.
///
/// `las::Writer`'s `Drop` closes a writer that is still open and panics on
/// failure, so a second failure (a full disk, for example) would hide the first.
fn close(mut writer: LasWriter) -> Result<()> {
    if let Err(err) = writer.close() {
        std::mem::forget(writer);
        return Err(err).context("Failed to close the LAS file");
    }
    Ok(())
}

impl Drop for LasFile {
    fn drop(&mut self) {
        // Errors are ignored: the caller already has the one that abandoned
        // this file, and after a commit there is nothing left to delete.
        if let Some(writer) = self.writer.take() {
            let _ = close(writer);
        }
        let _ = std::fs::remove_file(&self.temp_path);
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use crate::test_utils::read_las;
    use std::path::Path;

    fn las_file(dir: &Path, has_color: bool) -> LasFile {
        let header = las_header(None, has_color, LasVersion::default());
        LasFile::new(dir.join("0.las"), header, None)
    }

    /// Writes one point with `color` and returns the color read back.
    fn color_written(color: Option<las::Color>, has_color: bool) -> Option<las::Color> {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut file = las_file(dir.path(), has_color);
        let point = las::Point {
            color,
            ..Default::default()
        };
        assert!(file.write(point).expect("write point"));
        file.commit().expect("commit");
        let (_, points) = read_las(&dir.path().join("0.las"));
        points[0].color
    }

    #[test]
    fn missing_color_is_written_as_black() {
        assert_eq!(color_written(None, true), Some(las::Color::default()));
    }

    #[test]
    fn existing_color_is_kept() {
        let color = las::Color::new(1, 2, 3);
        assert_eq!(color_written(Some(color), true), Some(color));
    }

    #[test]
    fn color_is_dropped_when_the_file_has_none() {
        assert_eq!(color_written(None, false), None);
        assert_eq!(color_written(Some(las::Color::new(1, 2, 3)), false), None);
    }

    #[test]
    fn commit_publishes_only_the_final_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut file = las_file(dir.path(), false);
        let point = las::Point {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            ..Default::default()
        };
        assert!(file.write(point).expect("write point"));
        let temp_path = file.temp_path.clone();

        let published = file.commit().expect("commit");

        assert_eq!(published.points, 1);
        assert!(!temp_path.exists(), "temporary file should be renamed away");
        let (header, _) = read_las(&dir.path().join("0.las"));
        assert_eq!(header.number_of_points(), 1);
    }

    #[test]
    fn drop_removes_the_partial_file_and_keeps_an_existing_las() {
        let dir = tempfile::tempdir().expect("temp dir");
        let final_path = dir.path().join("0.las");
        std::fs::write(&final_path, b"previous").expect("seed previous output");
        let mut file = las_file(dir.path(), false);
        assert!(file.write(las::Point::default()).expect("write point"));
        let temp_path = file.temp_path.clone();
        assert!(temp_path.is_file(), "points should already be on disk");

        drop(file);

        assert!(!temp_path.exists(), "partial file should be removed");
        assert_eq!(
            std::fs::read(&final_path).expect("read previous output"),
            b"previous"
        );
    }
}
