use std::path::PathBuf;
use walkdir::WalkDir;
use crate::engine;
pub fn batch_scan(paths: Vec<PathBuf>) {
    for path in paths {
        for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            match entry.path().extension().and_then(|s| s.to_str()) {
                Some("png") | Some("jpg") => {
                    //send path to image.rs for processing. Make catch function next
                }
                Some("mp4") | Some("mkv") => {
                    //send path to video.rs for processing. Use vectors for queues
                }
                _ => {}
            }
        }

    }

}