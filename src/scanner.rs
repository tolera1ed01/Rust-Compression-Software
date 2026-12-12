use std::path::PathBuf;
use std::sync::mpsc::Sender;
use walkdir::WalkDir;
use crate::engine::CompressionJob;

pub fn batch_scan(paths: Vec<PathBuf>, tx: Sender<CompressionJob>) {
    for path in paths {
        for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            match entry.path().extension().and_then(|s| s.to_str()) {
                Some("png") | Some("jpg") => {
                    tx.send(CompressionJob::Image(entry.into_path())).unwrap()
                }
                Some("mp4") | Some("mkv") => {
                    tx.send(CompressionJob::Video(entry.into_path())).unwrap()
                }
                _ => {}
            }
        }

    }

}