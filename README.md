# Automation Framework

Test automation framework with tests written as wiki pages in [FitNesse](https://fitnesse.org) (Slim).
The fixtures are written in **Rust**: they drive a browser with
[playwright-rs](https://crates.io/crates/playwright-rs) or call REST APIs with
[reqwest](https://crates.io/crates/reqwest), and talk to FitNesse through the
[rust_slim](https://github.com/killertux/temoc/tree/master/rust_slim) Slim server.

FitNesse itself is a Java application, so a JDK is still needed to run the wiki. There is no Java code
in this repository.

## Layout

```
Cargo.toml                 Cargo workspace
automation-core/           Rust crate: the fixtures and the Slim server binary
  src/main.rs              Slim server started by FitNesse (COMMAND_PATTERN)
  src/ui/                  utils.UI       browser automation (Playwright)
  src/http.rs              utils.Http     REST calls
  src/common.rs            utils.Common   string, date, random-data and hash helpers
  src/regex_util.rs        utils.Regex
  src/file_util.rs         utils.FileUtil file, zip and FTP helpers
  src/log.rs               utils.Log      logging (stderr + automation.log.<yyyy-MM-dd-HH>)
  skills/                  Cursor agent skills for writing FitNesse pages
fitnesse-tests/
  FitNesseRoot/            the wiki (test suites)
  run-fitnesse.sh          builds the Slim server and starts FitNesse
vendor/                    rust_slim 0.3.1 with up-to-date dependencies (see below)
```

All fixtures are registered under the `utils` package, so wiki pages use `|import|utils|` (done once in
`FrontPage/SetUp.wiki`) and `|Script|UI|`, `|Script|Http|`, ... Slim method names are the Java-style
names (`getPageTitle`), which rust_slim maps to the Rust methods (`get_page_title`).

## Requirements

- Rust 1.95 or newer (`rustup`, https://rustup.rs)
- JDK 25 (LTS) or newer, for FitNesse. For example `brew install --cask temurin@25`, or set `JAVA_HOME`.
- Google Chrome for `chrome` / `chromehd`, Microsoft Edge for `edge`.
- Firefox and WebKit are Playwright builds that must be installed once:

```
cargo run --release -p automation-core -- install-browsers firefox webkit
```

The first `cargo build` downloads the Playwright driver (Playwright 1.65.2 with Node.js) for your
platform, so it needs network access once.

## Run

```
cd fitnesse-tests
./run-fitnesse.sh
```

The script builds `automation-core` in release mode, downloads FitNesse and the Bootstrap-plus theme
into `fitnesse-tests/lib/` (checksums are verified), copies the agent skills into
`fitnesse-tests/.cursor/skills/automation-core/`, and starts FitNesse at http://localhost:4443.
Use the links on the front page to run a suite. Stop FitNesse with Ctrl+C.

Run a suite or page once from the command line (exit code = number of failed pages):

```
./run-fitnesse.sh FrontPage.UiCases
./run-fitnesse.sh FrontPage.ApiCases
./run-fitnesse.sh FrontPage.UtilityCases
```

| Variable | Effect |
|---|---|
| `FITNESSE_PORT` | Port of the wiki (default 4443) |
| `JAVA_HOME` | JDK used for FitNesse |
| `HEADLESS=true` | Run every browser headless |
| `RUST_LOG` | Log level of the fixtures, e.g. `debug` (default `info`) |

Unit tests of the fixtures: `cargo test` from the repository root.

## Suites

| Suite | What it covers |
|---|---|
| `UiCases` | Login and title checks on public demo sites, plus `UiFixtureCoverage`, which exercises every `utils.UI` method against the local page `FitNesseRoot/files/testpages/ui-playground.html` |
| `ApiCases` | GET/POST and status codes against jsonplaceholder.typicode.com |
| `UtilityCases` | `utils.Common`, `utils.Regex`, `utils.FileUtil`, `utils.Log` |

## `utils.UI`

```
!|Script|UI|
|$driver=|initialize;|chromehd|en-US|
|launchBrowser;|https://example.com|$driver|
|check|getPageTitle;|$driver|Example Domain|
|closeBrowser;|$driver|
```

- Browsers for `initialize;`: `chrome`, `chromehd` (headless Chrome), `firefox`, `safari` / `webkit`,
  `edge`. Anything else starts Playwright's Chromium.
- `findBy` is one of `id`, `name`, `xpath`, `cssselector` (or `css`), `classname`, `linktext`, `tagname`.
- **Dialogs** are answered when they open, because Playwright freezes the page until a dialog is answered.
  Choose the answer before the action: `|setDialogAction;|dismiss|$driver|` (default `accept`),
  `|promptAlert;|text|$driver|` for prompts. `isAlertPresent` / `getPopupMessage` report the last dialog.
- Frames: Playwright selectors pierce frames; `switchToFrame` only checks that the frame exists.
- WebKit cannot open `file://` pages, so `UiFixtureCoverage` uses Chrome; WebKit works with http(s) pages.

## Differences from the Java fixtures

The wiki syntax and method names are unchanged. Behaviour changes:

- **Symbol names must be letters only** (`$driver`, `$body`); rust_slim rejects `$user1` or `$auth_token`.
- `utils.Http` sends the headers from `addHeader` and the token from `setAuthorizationToken` with every
  request method (Java: only POST). They stay set until `|clearHeaders;|`. `getHeader` looks up the header
  by name first. `setVerifyCertificates;|true|` turns on HTTPS certificate checks (off by default, as before).
- `utils.Common.comparisonResult` uses the requested operator (Java fell through to `!=`);
  `getCurrentDateTimeStamp` with an unknown format returns `yyyy-MM-dd`.
- `utils.FileUtil.appendFileContent` and `appendFileContentOnNLIfNotExists` append instead of overwriting,
  FTP passwords are no longer logged, and `unzipFile` rejects entries that would land outside the target.
- `utils.UI.formSubmit` waits for the page the form loads; `takeScreenshot` creates missing folders.
- Not ported: the `Http(uri)` constructor and `Log.appendCharacter`; neither can be used from a wiki page.

## Vendored rust_slim

`vendor/` contains rust_slim 0.3.1, slim_protocol 0.3.1 and rust_slim_macros 0.2.0 from
[killertux/temoc](https://github.com/killertux/temoc) (MIT OR Apache-2.0), changed only to use
thiserror 2, convert_case 0.12 and scraper 0.29. The root `Cargo.toml` points crates.io to these copies
with `[patch.crates-io]`. Once upstream publishes a release with these versions, delete `vendor/` and the
`[patch.crates-io]` section. `vendor/UPSTREAM.md` has the patch and the pull request text.

## Library versions

| Library | Version |
|---|---|
| Rust edition | 2024 (Rust 1.95+) |
| rust_slim (vendored) | 0.3.1 |
| playwright-rs (Playwright) | 0.22.0 (1.65.2) |
| tokio | 1.54 |
| reqwest | 0.13 |
| FitNesse | 20261101 |
| Bootstrap-plus theme | 2.1.0-BETA-1 |
| JDK for FitNesse | 25 LTS |
