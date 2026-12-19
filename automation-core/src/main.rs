use rust_slim::PortSlimServer;

const USAGE: &str = "usage:
  automation-core [-s <seconds>] <port>          Slim server (started by FitNesse)
  automation-core install-browsers [<browser>...] install Playwright browsers, e.g. firefox webkit";

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("install-browsers") => install_browsers(&args[1..]),
        Some("-h" | "--help") | None => {
            println!("{USAGE}");
            Ok(())
        }
        Some(_) => serve(args),
    }
}

fn serve(args: Vec<String>) -> anyhow::Result<()> {
    let _log_guard = automation_core::log::init();
    // FitNesse starts the server as `<COMMAND_PATTERN> [-s <seconds>] <port>`.
    let mut server = PortSlimServer::listen_from_args(args)?;
    automation_core::register_fixtures(&mut server);
    server.run()?;
    Ok(())
}

fn install_browsers(browsers: &[String]) -> anyhow::Result<()> {
    let names: Vec<&str> = browsers.iter().map(String::as_str).collect();
    let selection = if names.is_empty() {
        None
    } else {
        Some(names.as_slice())
    };
    automation_core::runtime::block_on(playwright_rs::install_browsers(selection))?;
    Ok(())
}
