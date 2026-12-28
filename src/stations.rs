use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufWriter, Write as _},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use e57::PointCloud;
use serde::Serialize;

#[derive(Debug, Default, Serialize)]
struct Station {
    x: f64,
    y: f64,
    z: f64,
}

/// Writes `<output_dir>/stations.json`, which maps the index of each point cloud
/// to the translation of its pose. Returns the path of the file.
pub(crate) fn save_stations(output_dir: &Path, pointclouds: &[PointCloud]) -> Result<PathBuf> {
    let stations: BTreeMap<usize, Station> = pointclouds
        .iter()
        .map(|pointcloud| {
            pointcloud
                .transform
                .as_ref()
                .map_or_else(Station::default, |t| Station {
                    x: t.translation.x,
                    y: t.translation.y,
                    z: t.translation.z,
                })
        })
        .enumerate()
        .collect();

    std::fs::create_dir_all(output_dir).with_context(|| {
        format!(
            "Couldn't find or create output dir {}.",
            output_dir.display()
        )
    })?;
    let path = output_dir.join("stations.json");
    let file =
        File::create(&path).with_context(|| format!("Failed to create {}.", path.display()))?;
    let mut writer = BufWriter::new(file);
    serde_json::to_writer(&mut writer, &stations)?;
    writer.flush()?;

    Ok(path)
}
