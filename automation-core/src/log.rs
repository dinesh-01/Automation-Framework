use std::path::PathBuf;

use rust_slim::fixture;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use crate::file_util;

const LOG_DIR: &str = ".";
const LOG_PREFIX: &str = "automation.log";

/// Logs to stderr and to an hourly rolled `automation.log.<yyyy-MM-dd-HH>`
/// file in the working directory. Stdout is left alone because the Slim
/// stdio transport (port 1) uses it for the protocol.
///
/// The level defaults to `info` and can be changed with `RUST_LOG`.
pub fn init() -> Option<WorkerGuard> {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,playwright_rs=warn"));
    let file_appender = tracing_appender::rolling::hourly(LOG_DIR, LOG_PREFIX);
    let (file_writer, guard) = tracing_appender::non_blocking(file_appender);
    let result = tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_writer(std::io::stderr).with_target(false))
        .with(
            fmt::layer()
                .with_writer(file_writer)
                .with_ansi(false)
                .with_target(false),
        )
        .try_init();
    result.ok().map(|_| guard)
}

pub fn current_log_file() -> PathBuf {
    let suffix = chrono::Utc::now().format("%Y-%m-%d-%H");
    PathBuf::from(LOG_DIR).join(format!("{LOG_PREFIX}.{suffix}"))
}

/// Slim fixture `utils.Log`.
#[derive(Default)]
pub struct Log;

#[fixture("utils.Log")]
impl Log {
    pub fn info(&self, message: String) {
        tracing::info!("{message}");
    }

    pub fn error(&self, message: String) {
        tracing::error!("{message}");
    }

    pub fn debug(&self, message: String) {
        tracing::debug!("{message}");
    }

    /// Deletes the log files in the working directory.
    pub fn clean_up(&self) -> Result<(), String> {
        let files: Vec<String> = std::fs::read_dir(LOG_DIR)
            .map_err(|e| e.to_string())?
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                path.is_file() && (name.ends_with(".log") || name.starts_with(LOG_PREFIX))
            })
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        file_util::delete_paths(&files)
    }

    pub fn get_log_file_path(&self) -> String {
        let path = current_log_file();
        tracing::info!("Log directory path is: {}", path.display());
        path.to_string_lossy().into_owned()
    }
}
