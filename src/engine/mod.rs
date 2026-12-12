use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use thread_priority::*;

pub mod video;
pub mod image;

pub enum CompressionJob {
    Image(PathBuf),
    Video(PathBuf),
}

pub fn start_worker(rx: Receiver<CompressionJob>) {
    assert!(set_current_thread_priority(ThreadPriority::Min).is_ok());
    for received in rx {
        match received {
            CompressionJob::Image(path) => { image::compress(path) }
            CompressionJob::Video(path) => { video::compress(path) }
        }
    }
}