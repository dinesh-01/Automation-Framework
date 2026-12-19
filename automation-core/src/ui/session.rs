use std::sync::{Arc, Mutex};

use playwright_rs::{
    Browser, BrowserContext, BrowserContextOptions, LaunchOptions, Page, Playwright, Viewport,
};

use crate::runtime::block_on;

pub const TIMEOUT_MS: f64 = 12_000.0;

/// What happens to a JavaScript dialog (alert, confirm, prompt) as soon as it
/// opens. Playwright freezes the page until a dialog is answered, so the
/// answer has to be chosen before the action that opens it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogAction {
    Accept,
    Dismiss,
}

pub struct DialogState {
    pub action: DialogAction,
    pub prompt_text: Option<String>,
    pub last_message: Option<String>,
}

/// One browser started by `initialize`. The wiki stores it in `$driver`.
pub struct Session {
    playwright: Playwright,
    browser: Browser,
    context: BrowserContext,
    pub page: Page,
    pub dialogs: Arc<Mutex<DialogState>>,
}

impl Session {
    /// `browser` is chrome, chromehd (headless chrome), firefox, safari or
    /// webkit, edge; anything else starts Chromium. `HEADLESS=true` forces
    /// headless mode for every browser.
    pub fn start(browser: &str, locale: &str) -> Result<Session, String> {
        let name = browser.to_lowercase();
        let headless = name == "chromehd"
            || std::env::var("HEADLESS").is_ok_and(|v| v.eq_ignore_ascii_case("true"));
        tracing::info!("Initializing browser {browser}");
        block_on(async {
            let playwright = Playwright::launch().await.map_err(|e| e.to_string())?;
            let mut options = LaunchOptions::new().headless(headless);
            let browser_type = match name.as_str() {
                "firefox" => playwright.firefox(),
                "safari" | "webkit" => playwright.webkit(),
                "edge" => {
                    options = options.channel("msedge".into());
                    playwright.chromium()
                }
                "chrome" | "chromehd" => {
                    options = options.channel("chrome".into());
                    playwright.chromium()
                }
                _ => playwright.chromium(),
            };
            let browser = browser_type
                .launch_with_options(options)
                .await
                .map_err(|e| e.to_string())?;
            let mut context_options = BrowserContextOptions::builder().viewport(Viewport {
                width: 1600,
                height: 900,
            });
            if !locale.is_empty() {
                context_options = context_options.locale(locale.to_string());
            }
            let context = browser
                .new_context_with_options(context_options.build())
                .await
                .map_err(|e| e.to_string())?;
            context.set_default_timeout(TIMEOUT_MS).await;
            let page = context.new_page().await.map_err(|e| e.to_string())?;

            let dialogs = Arc::new(Mutex::new(DialogState {
                action: DialogAction::Accept,
                prompt_text: None,
                last_message: None,
            }));
            let state = Arc::clone(&dialogs);
            page.on_dialog(move |dialog| {
                let state = Arc::clone(&state);
                async move {
                    let (action, prompt_text) = {
                        let mut state = state.lock().unwrap_or_else(|e| e.into_inner());
                        state.last_message = Some(dialog.message().to_string());
                        (state.action, state.prompt_text.clone())
                    };
                    tracing::info!("Dialog '{}' answered with {action:?}", dialog.message());
                    match action {
                        DialogAction::Accept => dialog.accept(prompt_text.as_deref()).await,
                        DialogAction::Dismiss => dialog.dismiss().await,
                    }
                }
            })
            .await
            .map_err(|e| e.to_string())?;

            Ok(Session {
                playwright,
                browser,
                context,
                page,
                dialogs,
            })
        })
    }

    pub fn context(&self) -> &BrowserContext {
        &self.context
    }

    pub fn close(&self) -> Result<(), String> {
        block_on(async {
            self.context.close().await.map_err(|e| e.to_string())?;
            self.browser.close().await.map_err(|e| e.to_string())?;
            self.playwright.shutdown().await.map_err(|e| e.to_string())
        })
    }

    pub fn dialogs(&self) -> std::sync::MutexGuard<'_, DialogState> {
        self.dialogs.lock().unwrap_or_else(|e| e.into_inner())
    }
}
