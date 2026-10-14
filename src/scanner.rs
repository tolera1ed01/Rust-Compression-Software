use std::path::PathBuf;
use walkdir::WalkDir;
use crate::engine;

pub fn batch_scan(paths: Vec<PathBuf>) {
    for path in paths {
        for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            match entry.path().extension().and_then(|s| s.to_str()) {
                Some("png") | Some("jpg") => {
                    engine::image::enqueue_image(entry.path().to_path_buf());
                }
                Some("mp4") | Some("mkv") => {
                    engine::video::enqueue_video(entry.path().to_path_buf());
                }
                _ => {}
            }
        }

    }

}