---
name: fitnesse-ui-fixture
description: Author FitNesse Slim script tables for browser tests using utils.UI (Playwright). Use when generating or editing UI wiki tests, natural-language steps, or Cursor-driven test creation.
---
# FitNesse UI fixture (`utils.UI`)

## When to use

- Browser flows: open URL, click, type, wait, assertions on page text/title.
- Do **not** use for REST APIs (use `fitnesse-http-fixture`).

## Prerequisites

- `FrontPage/SetUp.wiki` must import `utils` (project template does this).
- Slim test system: `!define TEST_SYSTEM {slim}` on root content.

## Script table shape

```
!|Script|UI|
|$driver=|initialize;|<browser>|<locale>|
|launchBrowser;|<url>|$driver|
|... actions ...|$driver|
|closeBrowser;|$driver|
```

- **Browser**: `chrome`, `chromehd` (headless), `firefox`, `safari` / `webkit`, `edge`.
- **Locale**: e.g. `en-US`.
- Pass **`$driver`** as the last argument on instance methods.

## findBy values

`id`, `name`, `xpath`, `cssselector` / `css`, `classname`, `linktext`, `tagname`.

## Common commands

| Intent | Row pattern |
|--------|-------------|
| Click | `\|click;\|<identifier>\|<findBy>\|$driver\|` |
| Type | `\|sendKeys;\|<identifier>\|<findBy>\|<text>\|$driver\|` |
| Read text | `\|$var=\|getText;\|<identifier>\|<findBy>\|$driver\|` |
| Assert title | `\|check\|getPageTitle;\|$driver\|<expected>\|` |
| Wait visible | `\|waitForElementToBeDisplayed;\|<id>\|<findBy>\|<seconds>\|$driver\|` |
| Screenshot | `\|takeScreenshot;\|<fileName>\|$driver\|` |
| Type into the n-th match | `\|sendKeys;\|<identifier>\|<findBy>\|<position>\|<text>\|$driver\|` |

## Dialogs (alert, confirm, prompt)

Playwright answers a dialog the moment it opens, so choose the answer **before** the action:

```
|setDialogAction;|dismiss|$driver|
|click;|confirm-button|id|$driver|
|check|getPopupMessage;|$driver|Are you sure?|
```

- Default action is `accept`. `promptAlert;|<text>|$driver|` sets the text for the next prompt.
- `isAlertPresent` / `getPopupMessage` report the last dialog; `acceptAlert` / `dismissAlert` clear it.

## Assertions with `utils.Common`

```
!|Script|Common|
|check|checkIfStringExistsIn;|<substring>|<var>|true|
```

## Example (minimal)

```
!|Script|UI|
|$driver=|initialize;|chromehd|en-US|
|launchBrowser;|https://example.com|$driver|
|check|getPageTitle;|$driver|Example Domain|
|closeBrowser;|$driver|
```

## Authoring notes

- Prefer stable `id` or `cssselector` over long xpath when possible.
- Always `closeBrowser` in the test (or suite teardown) to free Playwright.
- Symbol names must be letters only: `$driver`, `$message` work; `$user1` or `$auth_token` do not.
- Fixtures are Rust (`automation-core/src/ui/`). After changing them, restart FitNesse with
  `fitnesse-tests/run-fitnesse.sh`, which rebuilds the Slim server.