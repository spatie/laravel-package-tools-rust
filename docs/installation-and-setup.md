---
title: Installation
weight: 3
---

- Requires Rust 1.99 or newer and Laravel Rust 0.1.0 or newer, below 1.0. Install Rust using [rustup](https://rustup.rs/).
- Version 0.1.4 accepts the full pre-1.0 framework range. Future 0.x minor releases may contain breaking APIs; CI tests the lowest and newest available versions.
- Commit `Cargo.lock` so applications and CI use the same resolved dependencies.

```toml
[dependencies]
laravel = { package = "laravel-rust", version = ">=0.1.0, <1.0", default-features = false }
spatie-laravel-package-tools = ">=0.1.4, <1.0"
```

- The default features do not select a database driver.
- Enable `database` for `.migrations(...)`. The application must select a native database driver on its `laravel` dependency.
- Enable `sqlite` to select the native SQLite driver and migration support together.
- Register providers explicitly with `Application::configure().with_providers(...)`.

For local development, replace the registry dependency with `{ path = "../laravel-package-tools-rust" }`.
