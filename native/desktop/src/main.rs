mod catalog;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let catalog = match catalog::CatalogClient::new() {
        Ok(client) => std::sync::Arc::new(client),
        Err(error) => {
            ui.set_search_status(error.to_string().into());
            return ui.run();
        }
    };

    ui.on_navigate(|page| {
        println!("Navigate: {page}");
    });

    let weak_ui = ui.as_weak();
    ui.on_search_requested(move |query| {
        let query = query.trim().to_owned();
        if query.is_empty() {
            if let Some(ui) = weak_ui.upgrade() {
                ui.set_search_status("Enter a track, artist, or album name.".into());
                ui.set_search_results("".into());
            }
            return;
        }

        let client = catalog.clone();
        let weak_ui = weak_ui.clone();
        if let Some(ui) = weak_ui.upgrade() {
            ui.set_search_status(format!("Searching for {query}…").into());
            ui.set_search_results("".into());
        }

        let _ = std::thread::Builder::new()
            .name("monochrome-catalog-search".into())
            .spawn(move || {
                let result = client.search(&query);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = weak_ui.upgrade() else { return };
                    match result {
                        Ok(tracks) if tracks.is_empty() => {
                            ui.set_search_status("No tracks found. Try another search.".into());
                            ui.set_search_results("".into());
                        }
                        Ok(tracks) => {
                            let count = tracks.len();
                            let lines = tracks.iter().enumerate().map(|(index, track)| {
                                let duration = format!("{}:{:02}", track.duration_seconds / 60, track.duration_seconds % 60);
                                let album = if track.album.is_empty() { String::new() } else { format!("  ·  {}", track.album) };
                                let artwork = if track.artwork.is_some() { "  ·  artwork available" } else { "" };
                                format!("{:02}. {}\n    {}{}  ·  {}{}", index + 1, track.title, track.artists, album, duration, artwork)
                            }).collect::<Vec<_>>().join("\n\n");
                            ui.set_search_status(format!("{count} tracks found · Catalog API").into());
                            ui.set_search_results(lines.into());
                        }
                        Err(error) => {
                            ui.set_search_status(error.to_string().into());
                            ui.set_search_results("".into());
                        }
                    }
                });
            });
    });

    ui.on_play_pause_requested(|| {
        println!("Playback engine integration is the next milestone.");
    });

    ui.run()
}
