# Automation Framework

Java/Maven test automation framework built on FitNesse (Slim) and Selenium.

## Modules

- `automation-core` - reusable library
  - `web.UI` - Selenium WebDriver helpers (Chrome, Firefox, IE, Safari, remote grid)
  - `web.Http` - HTTP/HTTPS REST request helpers
  - `common.Common`, `common.Regex`, `common.Log` - general helpers and logging
  - `environment.FileUtil` - file utilities
- `fitnesse-tests` - FitNesse wiki (`FitNesseRoot`) with the test suites; depends on `automation-core`

## Build and run

```
cd automation-core && mvn clean install
cd ../fitnesse-tests && mvn test -Pfitnesse
```

FitNesse runs on port 4443. Requires a JDK (tested with 17) and Chrome.
