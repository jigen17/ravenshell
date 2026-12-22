//! Hot-reload policy for the wallpaper section: the watcher emits a signal,
//! this service is the `reload()` that answers it — load via
//! [`ConfigLoader`], check the section's schema validation, keep the last
//! good config on any failure, and swap only when the parsed section
//! actually changed.

use std::path::PathBuf;

use futures::StreamExt as _;

use super::loader::ConfigLoader;
use super::schema::ConfigSection;
use super::schema::wallpaper::WallpaperConfig;
use super::watch::watch_config_file;

/// Load the wallpaper section from its JSON file and run schema validation.
pub async fn load_wallpaper(loader: &ConfigLoader) -> Result<WallpaperConfig, String> {
    let config = loader
        .load_json::<WallpaperConfig>(WallpaperConfig::FILE_NAME)
        .await
        .map_err(|error| error.to_string())?;
    let violations = config.validate();
    if !violations.is_empty() {
        let messages = violations
            .iter()
            .map(|v| {
                format!(
                    "{}.{field}: {message}",
                    v.section,
                    field = v.field,
                    message = v.message
                )
            })
            .collect::<Vec<_>>()
            .join("; ");
        return Err(messages);
    }
    Ok(config)
}

fn describe(config: &WallpaperConfig) -> String {
    format!(
        "wallpaper={} dir={} fill={:?} transition={:?} duration_ms={} randomized={}",
        config.wallpaper.display(),
        config.dir.display(),
        config.fill_mode,
        config.transition,
        config.transition_duration_ms,
        config.randomized,
    )
}

/// Watch `<config_root>/wallpaper.json` on a background thread and print each
/// accepted reload (wallpaper path included) to stdout.
///
/// The thread owns the watcher handle and the current (last good) config, so
/// hot reload works independently of the UI loop. Dropping/ending the thread
/// (process exit) ends watching. Returns the thread handle.
pub fn spawn_wallpaper_hot_reload(config_root: PathBuf) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let loader = ConfigLoader::new(config_root.clone());
        // The watcher needs the directory to exist; the file itself does not
        // (its later creation is an event too).
        if let Err(error) = std::fs::create_dir_all(&config_root) {
            eprintln!(
                "wallpaper config: cannot create {}: {error}",
                config_root.display()
            );
            return;
        }

        smol::block_on(async move {
            let mut current = match load_wallpaper(&loader).await {
                Ok(config) => {
                    println!("wallpaper config loaded: {}", describe(&config));
                    config
                }
                Err(error) => {
                    eprintln!("wallpaper config: {error}; using defaults");
                    WallpaperConfig::default()
                }
            };

            let (tx, mut rx) = futures::channel::mpsc::unbounded();
            let path = loader.path_for(WallpaperConfig::FILE_NAME);
            let _watcher = match watch_config_file(path, tx) {
                Ok(watcher) => watcher,
                Err(error) => {
                    eprintln!(
                        "wallpaper config: cannot watch {}: {error}",
                        loader.path_for(WallpaperConfig::FILE_NAME).display()
                    );
                    return;
                }
            };

            while let Some(_event) = rx.next().await {
                match load_wallpaper(&loader).await {
                    Ok(config) if config == current => {}
                    Ok(config) => {
                        println!("wallpaper config reloaded: {}", describe(&config));
                        current = config;
                    }
                    Err(error) => {
                        eprintln!(
                            "wallpaper config: reload failed: {error}; keeping previous config"
                        );
                    }
                }
            }
        });
    })
}
