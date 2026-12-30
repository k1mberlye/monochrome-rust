mod catalog;
mod library;

use catalog::{CatalogClient, TrackSummary};
use library::{Library, SavedTrack};
use slint::ComponentHandle;
use std::sync::{Arc, Mutex};

slint::include_modules!();

fn saved(track: &TrackSummary) -> SavedTrack {
    SavedTrack { id: track.id.clone(), title: track.title.clone(), artists: track.artists.clone(), album: track.album.clone(), duration_seconds: track.duration_seconds, artwork: track.artwork.clone() }
}

fn duration(seconds: u64) -> String { format!("{}:{:02}", seconds / 60, seconds % 60) }

fn render_tracks(items: &[SavedTrack], empty: &str) -> String {
    if items.is_empty() { return empty.to_owned(); }
    items.iter().enumerate().map(|(i, t)| {
        let album = if t.album.is_empty() { String::new() } else { format!("  ·  {}", t.album) };
        format!("{:02}  {}\n     {}{}  ·  {}", i + 1, t.title, t.artists, album, duration(t.duration_seconds))
    }).collect::<Vec<_>>().join("\n\n")
}

fn render_results(items: &[TrackSummary]) -> String {
    items.iter().enumerate().map(|(i, t)| {
        let album = if t.album.is_empty() { String::new() } else { format!("  ·  {}", t.album) };
        format!("{:02}  {}\n     {}{}  ·  {}", i + 1, t.title, t.artists, album, duration(t.duration_seconds))
    }).collect::<Vec<_>>().join("\n\n")
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let catalog = match CatalogClient::new() {
        Ok(client) => Arc::new(client),
        Err(error) => { ui.set_search_status(error.to_string().into()); return ui.run(); }
    };
    let library = Arc::new(Mutex::new(Library::load()));
    let last_results: Arc<Mutex<Vec<TrackSummary>>> = Arc::new(Mutex::new(Vec::new()));

    if let Ok(lib) = library.lock() {
        ui.set_library_content(render_tracks(lib.favorites(), "No favorites yet. Search the catalog and save a track here." ).into());
        ui.set_queue_content(render_tracks(lib.queue(), "Your queue is empty. Add a track from search results." ).into());
    }

    let weak = ui.as_weak();
    ui.on_navigate({
        let library = library.clone();
        move |page| {
            if let Some(ui) = weak.upgrade() {
                let subtitle = match page.as_str() {
                    "Home" => "Your music, without the noise.",
                    "Search" => "Find your next favorite track.",
                    "Discover" => "Explore the Monochrome catalog.",
                    "Library" => "The music you chose to keep.",
                    "Playlists" => "Your saved listening collection.",
                    "Queue" => "What you want to hear next.",
                    _ => "Make Monochrome yours.",
                };
                ui.set_page_subtitle(subtitle.into());
                if let Ok(lib) = library.lock() {
                    ui.set_library_content(render_tracks(lib.favorites(), "No favorites yet. Search the catalog and save a track here.").into());
                    ui.set_queue_content(render_tracks(lib.queue(), "Your queue is empty. Add a track from search results.").into());
                }
            }
        }
    });

    let weak = ui.as_weak();
    ui.on_search_requested({
        let catalog = catalog.clone();
        let last_results = last_results.clone();
        move |query| {
            let query = query.trim().to_owned();
            if query.is_empty() {
                if let Some(ui) = weak.upgrade() { ui.set_search_status("Enter a track, artist, or album name.".into()); }
                return;
            }
            if let Some(ui) = weak.upgrade() {
                ui.set_search_status(format!("Searching for {query}…").into());
                ui.set_search_results("Connecting to catalog…".into());
                ui.set_has_results(false);
            }
            let catalog = catalog.clone();
            let weak = weak.clone();
            let last_results = last_results.clone();
            let _ = std::thread::Builder::new().name("monochrome-catalog-search".into()).spawn(move || {
                let result = catalog.search(&query);
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = weak.upgrade() else { return; };
                    match result {
                        Ok(tracks) if tracks.is_empty() => {
                            if let Ok(mut last) = last_results.lock() { last.clear(); }
                            ui.set_search_status("No tracks found. Try another search.".into());
                            ui.set_search_results("Nothing matched that search. Try another artist or title.".into());
                            ui.set_has_results(false);
                        }
                        Ok(tracks) => {
                            let count = tracks.len();
                            let rendered = render_results(&tracks);
                            if let Ok(mut last) = last_results.lock() { *last = tracks; }
                            ui.set_search_status(format!("{count} tracks found · Monochrome Catalog").into());
                            ui.set_search_results(rendered.into());
                            ui.set_has_results(true);
                        }
                        Err(error) => {
                            ui.set_search_status(error.to_string().into());
                            ui.set_search_results("Catalog search failed. Check your connection and try again.".into());
                            ui.set_has_results(false);
                        }
                    }
                });
            });
        }
    });

    let weak = ui.as_weak();
    ui.on_favorite_first({
        let library = library.clone();
        let last_results = last_results.clone();
        move || {
            let track = last_results.lock().ok().and_then(|items| items.first().cloned());
            let Some(track) = track else { return; };
            if let Ok(mut lib) = library.lock() {
                match lib.toggle_favorite(saved(&track)) {
                    Ok(true) => if let Some(ui) = weak.upgrade() { ui.set_search_status(format!("Saved {} to Favorites.", track.title).into()); ui.set_favorite_label("♥  Saved".into()); ui.set_library_content(render_tracks(lib.favorites(), "No favorites yet.").into()); },
                    Ok(false) => if let Some(ui) = weak.upgrade() { ui.set_search_status(format!("Removed {} from Favorites.", track.title).into()); ui.set_favorite_label("♡  Save first result".into()); ui.set_library_content(render_tracks(lib.favorites(), "No favorites yet.").into()); },
                    Err(error) => if let Some(ui) = weak.upgrade() { ui.set_search_status(format!("Could not save library: {error}").into()); },
                }
            }
        }
    });

    let weak = ui.as_weak();
    ui.on_queue_first({
        let library = library.clone();
        let last_results = last_results.clone();
        move || {
            let track = last_results.lock().ok().and_then(|items| items.first().cloned());
            let Some(track) = track else { return; };
            if let Ok(mut lib) = library.lock() {
                match lib.enqueue(saved(&track)) {
                    Ok(()) => if let Some(ui) = weak.upgrade() { ui.set_search_status(format!("Added {} to the queue.", track.title).into()); ui.set_queue_content(render_tracks(lib.queue(), "Your queue is empty.").into()); },
                    Err(error) => if let Some(ui) = weak.upgrade() { ui.set_search_status(format!("Could not update queue: {error}").into()); },
                }
            }
        }
    });

    let weak = ui.as_weak();
    ui.on_clear_queue({
        let library = library.clone();
        move || if let Ok(mut lib) = library.lock() {
            match lib.clear_queue() {
                Ok(()) => if let Some(ui) = weak.upgrade() { ui.set_queue_content("Your queue is empty. Add a track from search results.".into()); ui.set_search_status("Queue cleared.".into()); },
                Err(error) => if let Some(ui) = weak.upgrade() { ui.set_search_status(format!("Could not clear queue: {error}").into()); },
            }
        }
    });

    ui.run()
}
