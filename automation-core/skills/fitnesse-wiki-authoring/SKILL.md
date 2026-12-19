---
name: fitnesse-wiki-authoring
description: Create FitNesse wiki pages, suites, and run links from test steps or natural language. Use with fitnesse-ui-fixture and fitnesse-http-fixture when the agent writes .wiki files under FitNesseRoot.
---
# FitNesse wiki authoring (agent workflow)

## File layout

- Wiki root: `fitnesse-tests/FitNesseRoot/` (when FitNesse runs, `cwd` is `fitnesse-tests`).
- Store tests under `FrontPage/`, e.g. `FrontPage/MySuite/MyTest.wiki`.

## Page properties (first lines)

**Test page**

```
---
Test
---
Short description of what is verified.

... script tables ...
```

**Suite page** (`MySuite.wiki` next to folder `MySuite/`)

```
---
Suite
---
!contents -R2 -g -p -f -h
```

## Naming and paths

- FitNesse page name = file path with `.` separators: `FrontPage.MySuite.MyTest`.
- Use alphanumeric names; avoid spaces in page names.

## Run links (default port 4443)

| Action | URL pattern |
|--------|-------------|
| Run one test | `http://localhost:4443/FrontPage.<Suite>.<Test>?test` |
| Run test (HTML) | `...?test&format=html` |
| Run suite | `http://localhost:4443/FrontPage.<Suite>?suite&format=html` |
| Open page | `http://localhost:4443/FrontPage.<Suite>.<Test>` |

Replace host/port if `FITNESSE_PORT` is overridden.

## NL / testcase steps → wiki workflow

1. Classify each step: **UI** → `fitnesse-ui-fixture`; **API** → `fitnesse-http-fixture`.
2. Pick suite folder under `FrontPage/` (create suite + `Suite.wiki` if new).
3. Write `<TestName>.wiki` with properties header and script tables.
4. Return **open** and **run** links to the user.

## Front page table (optional)

```
|'''Suite'''|'''Open'''|'''Run now'''|
|My suite|[[Open][.FrontPage.MySuite]]|[[Run][.FrontPage.MySuite?suite&format=html]]|
```

## Checklist before finishing

- [ ] Imports come from `SetUp` (`utils`); do not duplicate broken import tables on every page unless needed.
- [ ] UI tests use `$driver=` and `closeBrowser`.
- [ ] API tests use `setBaseUrl` + `getResponse` + `getStatusCode`.
- [ ] Symbol names (`$name=`) use letters only.
- [ ] User can run FitNesse: `fitnesse-tests/run-fitnesse.sh` (wiki) or
      `fitnesse-tests/run-fitnesse.sh FrontPage.<Suite>` (one run, exit code = failures).

## Sync agent skills from `automation-core`

The skills live in `automation-core/skills/`. `run-fitnesse.sh` copies them into
`fitnesse-tests/.cursor/skills/automation-core/` every time it starts.