---
name: fitnesse-http-fixture
description: Author FitNesse Slim script tables for REST tests using utils.Http. Use for API automation wiki pages or when steps describe HTTP GET/POST/PUT/DELETE.
---
# FitNesse HTTP fixture (`utils.Http`)

## When to use

- REST calls and status/body checks.
- Do **not** use for browser UI (use `fitnesse-ui-fixture`).

## Prerequisites

- `FrontPage/SetUp.wiki` imports `utils`.

## Script table shape

```
!|Script|Http|
|setBaseUrl;|<full-or-root-url>|
|$body=|getResponse;|<content-type>|<method>|<json-body-or-empty>|
|check|getStatusCode;|<code>|
```

- **Methods** (lowercase): `get`, `post`, `put`, `delete`.
- For GET/DELETE with no body, leave the last column empty.
- Post JSON example: `application/json` and `post` with body like `{"title":"foo","body":"bar","userId":1}`.

## Headers and auth (when needed)

```
|addHeader;|<name>|<value>|
|setAuthorizationToken;|<token>|
```

Call these before `getResponse`. Headers and the token are sent with every following request,
in every table, until `|clearHeaders;|` is called; clear them at the end of a test that sets them.

HTTPS certificates are not checked by default; `|setVerifyCertificates;|true|` turns checking on.

## Assertions on body

```
!|Script|Common|
|check|checkIfStringExistsIn;|<substring>|$body|true|
```

## Examples

**GET**

```
!|Script|Http|
|setBaseUrl;|https://jsonplaceholder.typicode.com/posts/1|
|$body=|getResponse;|application/json|get||
|check|getStatusCode;|200|
```

**POST**

```
!|Script|Http|
|setBaseUrl;|https://jsonplaceholder.typicode.com/posts|
|$body=|getResponse;|application/json|post|{"title":"foo","body":"bar","userId":1}|
|check|getStatusCode;|201|
```

## Authoring notes

- `setBaseUrl` sets the URL used by the following `getResponse` calls, also in later tables.
- The returned body has its line breaks removed (one line), so check for substrings such as `"id": 1`.
- Use public demo APIs only in samples unless the project documents otherwise.