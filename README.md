# Automation Framework

Java / Maven test automation framework. Tests are written as wiki pages in
[FitNesse](https://fitnesse.org) (Slim) and call Java fixtures that drive a browser
with [Playwright](https://playwright.dev/java/) or call REST APIs over HTTP.

## Modules

Maven **multi-module** project (`automation:automation-framework`). Build from the repo root.

| Module | Purpose |
|---|---|
| `automation-core` | Reusable fixture library (`automation:automation-core`) |
| `fitnesse-tests` | FitNesse wiki with the test suites; depends on `automation-core` |

### `automation-core`

All fixtures live in the `utils` package (`src/main/java/utils/`):

| Class | Description |
|---|---|
| `utils.UI` | Browser automation on Playwright for Java |
| `utils.Http` | HTTP/HTTPS REST helper (GET, POST, PUT, DELETE, headers, form parameters) |
| `utils.Common`, `utils.Regex`, `utils.Log` | String, date, random-data helpers and logging |
| `utils.FileUtil` | File utilities |

`utils.UI` keeps the `(identifier, findBy)` style of the old Selenium fixture. `findBy` is one of
`id`, `name`, `xpath`, `cssselector`, `classname`, `linktext`, `tagname`. The "driver" argument is a
Playwright `Page`:

```
!|Script|UI|
|$driver=|initialize;|chromehd|en-US|
|launchBrowser;|https://example.com|$driver|
|check|getPageTitle;|$driver|Example Domain|
|closeBrowser;|$driver|
```

Supported browsers for `initialize;`: `chrome`, `chromehd` (headless Chrome), `firefox`,
`safari` (WebKit), `edge`. Anything else starts Chromium. Set `-Dheadless=true` to force headless mode.

### Agent skills (Cursor / AI IDE)

Authoring skills for FitNesse live in **`automation-core`** (`src/main/resources/agent/skills/`) and ship inside the
`automation-core` jar under `automation-core/<skill-name>/SKILL.md`.

The **`fitnesse-tests`** module unpacks them into `fitnesse-tests/.cursor/skills/automation-core/` automatically when
you start FitNesse with the `fitnesse` profile (see **Build and run**). Open the **`fitnesse-tests`** folder as the
Cursor workspace so these skills are discovered.

Skills included: `fitnesse-ui-fixture`, `fitnesse-http-fixture`, `fitnesse-wiki-authoring`.

### `fitnesse-tests`

- `FitNesseRoot/FrontPage` holds a table linking to the two example suites. Each has an *open* link
  and a *run now* link (`?suite&format=html`):
  - `UiCases` - browser tests using `utils.UI`
  - `ApiCases` - REST tests using `utils.Http` (jsonplaceholder.typicode.com)
- `FrontPage/SetUp.wiki` imports the `utils` package for every test.
- The wiki uses the [Bootstrap-plus theme](https://github.com/praegus/fitnesse-bootstrap-plus-theme)
  (theme only, not the Praegus toolchain plugin). Local CSS tweaks are in
  `FitNesseRoot/files/fitnesse/bootstrap-plus/css/custom.css` (footer logo, tooltip box and recent
  test history are hidden because they need the plugin).

## Requirements

- JDK 17 or newer (built and tested with Temurin 17; `automation-core` also compiles on JDK 25)
- Maven 3.9+
- Google Chrome for `chrome` / `chromehd`. Other browsers are downloaded by Playwright:

```
cd automation-core
mvn exec:java -Dexec.mainClass=com.microsoft.playwright.CLI -Dexec.args="install"
```

(or from the repo root: `mvn -pl automation-core exec:java -Dexec.mainClass=com.microsoft.playwright.CLI -Dexec.args="install"`)

Set `JAVA_HOME`, for example in `~/.zshrc`:

```
export JAVA_HOME=/Library/Java/JavaVirtualMachines/temurin-17.jdk/Contents/Home
export PATH="$JAVA_HOME/bin:$PATH"
```

## Build and run

From the **repository root** (the command contributors should use):

```
mvn test -Pfitnesse
```

That single command:

1. **Installs the latest `automation-core`** (fixtures jar + agent skills packaged in the jar).
2. **Unpacks Cursor agent skills** into `fitnesse-tests/.cursor/skills/automation-core/`.
3. **Starts FitNesse** at http://localhost:4443 (use `-Dfitnesse.port=` for another port).

You do not need `-pl` or `-am` when you run this from the repo root. The parent build always refreshes `automation-core` first so new fixture changes are picked up automatically.

If you work inside the `fitnesse-tests` folder only, the same profile still runs `mvn test -Pfitnesse` there (it installs the sibling `automation-core` module when present).

For a compile-only install without starting the wiki:

```
mvn clean install
```

Open http://localhost:4443, then use the links on the front page to run the UI or API suite.
Stop FitNesse with Ctrl+C. Use another port with `-Dfitnesse.port=4456`.

## Library versions

| Library | Version |
|---|---|
| Java | 17 (`release 17`) |
| Playwright for Java | 1.66.0 |
| FitNesse | 20261101 |
| Bootstrap-plus theme | 2.1.0-BETA-1 |
| Apache HttpClient | 4.5.14 |
| reload4j (log4j 1.x API) | 1.2.26 |
| commons-io / commons-net / commons-lang3 | 2.22.0 / 3.13.0 / 3.22.0 |
| JUnit | 4.13.2 |

## History of the clean-up

- Folders renamed: `commonlibrary` -> `automation-core`, `kcV3` -> `fitnesse-tests`.
- `web.Selenium` (Selenium 3) replaced by `utils.UI` on Playwright; the chromedriver / IE driver binaries are
  no longer used.
- Removed unused code: Appium, database, mail, VMware, Testlink, JSON/REST (Jersey), AutoIt and other
  helpers, together with their dependencies, resources and old wiki pages.
- Removed old test data, run logs and the old test suites; the wiki starts fresh with example suites.

## Not covered by `utils.UI` (compared with the old Selenium class)

`validateTabOrder`, `changeElementView`, `changeClassName`, XPath generators, frame switching (Playwright
does not switch frames; use frame-aware locators) and the mobile/Appium features.
