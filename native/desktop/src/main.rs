slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;

    ui.on_navigate(|page| {
        println!("Navigate: {page}");
    });

    ui.on_search_requested(|query| {
        let query = query.trim();
        if !query.is_empty() {
            println!("Search requested: {query}");
        }
    });

    ui.on_play_pause_requested(|| {
        println!("Playback action requested");
    });

    ui.run()
}
