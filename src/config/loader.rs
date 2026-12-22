// src/config/loader.rs
use serde::{Serialize, de::DeserializeOwned};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot access {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("invalid config in {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("serialization failed: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("config validation failed:\n{}", .0.join("\n"))]
    Validation(Vec<String>),
}

/// Expand `~` or `~/` for *runtime* path usage (don't write expanded paths back).
pub fn expand_tilde(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    let Some(home) = dirs::home_dir() else {
        return path.to_path_buf();
    };
    if s == "~" {
        return home;
    }
    if let Some(rest) = s.strip_prefix("~/") {
        return home.join(rest);
    }
    path.to_path_buf()
}

pub struct ConfigLoader {
    config_root: PathBuf,
}

impl ConfigLoader {
    /// `~/.config/polymorpher` (with a safe fallback if `dirs::config_dir()` is None).
    pub fn default_root() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| expand_tilde(Path::new("~/.config")));
        base.join("polymorpher")
    }

    pub fn new(config_root: impl Into<PathBuf>) -> Self {
        Self {
            config_root: expand_tilde(&config_root.into()),
        }
    }

    pub fn path_for(&self, file_name: &str) -> PathBuf {
        self.config_root.join(file_name)
    }

    /// Load a JSON config section asynchronously. Missing file -> `T::default()`.
    pub async fn load_json<T>(&self, file_name: &str) -> Result<T, ConfigError>
    where
        T: DeserializeOwned + Default + Send + 'static,
    {
        let path = self.path_for(file_name);
        smol::unblock(move || {
            if !path.exists() {
                return Ok(T::default());
            }
            let content = fs::read_to_string(&path).map_err(|source| ConfigError::Io {
                path: path.clone(),
                source,
            })?;
            serde_json::from_str(&content).map_err(|source| ConfigError::Parse { path, source })
        })
        .await
    }

    /// Save a JSON config section atomically (temp file + rename) off the executor thread.
    pub async fn save_json<T>(&self, file_name: &str, value: &T) -> Result<(), ConfigError>
    where
        T: Serialize,
    {
        let path = self.path_for(file_name);
        let payload = serde_json::to_string_pretty(value)?;
        smol::unblock(move || {
            let parent = path.parent().unwrap_or_else(|| Path::new("."));
            fs::create_dir_all(parent).map_err(|source| ConfigError::Io {
                path: parent.to_path_buf(),
                source,
            })?;

            let tmp_path = parent.join(format!(
                ".{}.tmp-{}",
                path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("config"),
                std::process::id()
            ));

            fs::write(&tmp_path, payload.as_bytes()).map_err(|source| ConfigError::Io {
                path: tmp_path.clone(),
                source,
            })?;

            fs::rename(&tmp_path, &path).map_err(|source| ConfigError::Io {
                path: path.clone(),
                source,
            })?;

            Ok(())
        })
        .await
    }
}
