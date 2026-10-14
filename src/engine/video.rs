use std::path::PathBuf;
use std::collections::VecDeque;

pub fn enqueue_video(path: PathBuf) {
    let mut queue: VecDeque<PathBuf> = VecDeque::new();
    queue.push_back(path);

}