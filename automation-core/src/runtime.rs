use std::future::Future;
use std::sync::OnceLock;

use tokio::runtime::Runtime;

/// Slim calls fixtures synchronously, while Playwright is async. All fixtures
/// share one multi-threaded runtime so Playwright's background event tasks
/// (dialogs, page events) keep running between Slim instructions.
pub fn block_on<F: Future>(future: F) -> F::Output {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME
        .get_or_init(|| Runtime::new().expect("failed to start the tokio runtime"))
        .block_on(future)
}
