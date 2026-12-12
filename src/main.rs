pub mod scanner;
pub mod engine;

slint::include_modules!();
use rfd::FileDialog;
use crate::scanner::batch_scan;
use std::sync::mpsc::{Sender, Receiver};
use std::sync::mpsc;
use std::thread;
use crate::engine::CompressionJob;

fn main() -> Result<(), slint::PlatformError> {
    let (tx, rx): (Sender<CompressionJob>, Receiver<CompressionJob>) = mpsc::channel();
    thread::spawn(move || {
        engine::start_worker(rx)
    });

    let main_window = AppWindow::new()?;
    let tx_clone = tx.clone();
    main_window.on_trigger_dialogue( move || {
        let paths = FileDialog::new().pick_folders();

        if let Some(paths) = paths {
            batch_scan(paths, tx_clone.clone());

        }
    } );

    main_window.run()
}