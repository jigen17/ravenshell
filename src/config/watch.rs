//! Event-driven watching of a section config file, modelled on Quickshell's
//! `FileView` watcher: an OS-backed watcher (inotify / FSEvents /
//! ReadDirectoryChangesW via `notify`) is owned by the caller, and its only
//! job is to translate filesystem events into a [`ConfigEvent`] signal. It
//! never reads the file itself — reloading and parsing stay with the caller,
//! exactly like Quickshell's `onFileChanged: reload()` pattern. There is no
//! poller: idle means blocked in the OS event queue.
//!
//! The parent directory is watched (not the file) and events are filtered by
//! file name, so atomic temp-file+rename saves (which is how
//! [`super::loader::ConfigLoader::save_json`] writes) and delete/recreate
//! cycles are still caught.

use std::path::{Path, PathBuf};
use std::time::Duration;

use futures::channel::mpsc::UnboundedSender;
use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, DebouncedEventBatch, Debouncer, new_debouncer};

/// Debounce window coalescing one editor save's burst of raw events.
const DEBOUNCE: Duration = Duration::from_millis(250);

/// Signal pushed by the watcher (and by nothing else): the config file on
/// disk changed, or events were missed and everything must be re-read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigEvent {
    /// The watched file changed on disk.
    Changed(PathBuf),
    /// The OS backend reported missed events; reload defensively.
    Rescan,
}

/// Owned watcher handle. Dropping it ends watching (the debouncer guard stops
/// its thread and unregisters the OS watcher), mirroring Quickshell's owned
/// `QFileSystemWatcher` child that is torn down with its `FileView`.
pub struct ConfigWatcher {
    _debouncer: Debouncer<RecommendedWatcher>,
}

/// Watch `path`'s parent directory and forward [`ConfigEvent`]s to `tx`.
///
/// Restart semantics are just "drop the old [`ConfigWatcher`], call this
/// again". Returns the `notify` error if the debouncer or the OS watch on the
/// parent directory cannot be set up (e.g. the directory does not exist yet);
/// the caller decides whether that is fatal.
pub fn watch_config_file(
    path: PathBuf,
    tx: UnboundedSender<ConfigEvent>,
) -> Result<ConfigWatcher, notify::Error> {
    let watch_dir = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let target_name = path.file_name().map(|name| name.to_owned());

    let mut debouncer = new_debouncer(DEBOUNCE, move |result: DebounceEventResult| match result {
        Ok(DebouncedEventBatch::Events(events)) => {
            let changed = events.iter().any(|event| {
                event.path == path
                    || (target_name.is_some()
                        && event
                            .path
                            .file_name()
                            .is_some_and(|name| Some(name) == target_name.as_deref()))
            });
            if changed {
                let _ = tx.unbounded_send(ConfigEvent::Changed(path.clone()));
            }
        }
        Ok(DebouncedEventBatch::Rescan) => {
            let _ = tx.unbounded_send(ConfigEvent::Rescan);
        }
        Ok(_) => {}
        Err(error) => eprintln!("config watcher: {error}"),
    })?;

    debouncer
        .watcher()
        .watch(&watch_dir, RecursiveMode::NonRecursive)?;

    Ok(ConfigWatcher {
        _debouncer: debouncer,
    })
}
