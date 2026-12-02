---
title: Installation
weight: 3
---

- Requires Rust 1.99 or newer and `laravel-rust` 0.1.4 or a compatible later patch. Install Rust using [rustup](https://rustup.rs/).
- Version 0.1.3 is in development. Use the local checkout until its registry release.
- Commit `Cargo.lock` so applications and CI use the same resolved dependencies.

```toml
[dependencies]
laravel = { package = "laravel-rust", version = "0.1.4", default-features = false }
spatie-laravel-package-tools = { path = "../laravel-package-tools-rust" }
```

- The default features do not select a database driver.
- Enable `database` for `.migrations(...)`. The application must select a native database driver on its `laravel` dependency.
- Enable `sqlite` to select the native SQLite driver and migration support together.
- Register providers explicitly with `Application::configure().with_providers(...)`.

For local development, replace the registry dependency with `{ path = "../laravel-package-tools-rust" }`.
