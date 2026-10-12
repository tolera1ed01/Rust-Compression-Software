pub mod database;
pub mod scanner;
pub mod analyzer;
pub mod engine;

slint::include_modules!();
use rfd::FileDialog;
use crate::scanner::batch_scan;

fn main() -> Result<(), slint::PlatformError> {
    let main_window = AppWindow::new()?;


    main_window.on_trigger_dialogue(|| {
        let paths = FileDialog::new().pick_folders();

        if let Some(paths) = paths {
            batch_scan(paths);

        }
    } );

    main_window.run()
}