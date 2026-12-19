# Vendored rust_slim

Source: https://github.com/killertux/temoc at commit `675af5c6844e3dad0368838fb543d57930773787`
(rust_slim 0.3.1, slim_protocol 0.3.1, rust_slim_macros 0.2.0; MIT OR Apache-2.0).

Only the dependency versions differ from upstream; `rust_slim-latest-deps.patch` is the full change.

| Crate | Dependency | Upstream | Here |
|---|---|---|---|
| rust_slim, slim_protocol | thiserror | 1 | 2 |
| rust_slim, rust_slim_macros | convert_case | 0.6 | 0.12 |
| rust_slim (feature `html-hash`) | scraper | 0.27 | 0.29 |

## Pull request for upstream

Apply the patch in a fork of killertux/temoc and open a pull request:

```
git clone https://github.com/<you>/temoc && cd temoc
git checkout -b update-rust-slim-dependencies
git apply ../Automation-Framework/vendor/rust_slim-latest-deps.patch
cargo test -p slim_protocol -p rust_slim_macros -p rust_slim --all-features
git commit -am "rust_slim: update thiserror to 2, convert_case to 0.12, scraper to 0.29"
git push -u origin update-rust-slim-dependencies
```

Title: `rust_slim: update thiserror to 2, convert_case to 0.12, scraper to 0.29`

Body:

> Updates the dependencies of `rust_slim`, `slim_protocol` and `rust_slim_macros` to their current major
> versions: thiserror 1 → 2, convert_case 0.6 → 0.12, scraper 0.27 → 0.29. No source changes are needed.
>
> - `cargo test -p slim_protocol -p rust_slim_macros -p rust_slim --all-features` passes (unit,
>   conformance end-to-end, fixture macro and compile-fail tests).
> - `convert_case` 0.12 gives the same snake-case names as 0.6 for the method names I checked
>   (118 Java-style names, including acronyms like `getHTMLText` and digits like `get2ndValue`), so
>   Slim method dispatch is unchanged.
> - Verified against FitNesse 20261101 with a Playwright/HTTP fixture suite.

When a release with these versions is on crates.io, delete `vendor/` and the `[patch.crates-io]`
section of the root `Cargo.toml`.
