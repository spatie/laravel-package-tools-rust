---
title: Installation
weight: 3
---

- Requires Rust 1.99 or newer and Laravel Rust 0.3.0 or newer, below 1.0. Install Rust using [rustup](https://rustup.rs/).
- Version 0.1.8 uses Laravel Rust 0.3's migration types and database macros. Applications staying on Laravel Rust 0.1 or 0.2 must use Package Tools 0.1.7 or earlier. CI tests the lowest and newest supported framework versions.
- Commit `Cargo.lock` so applications and CI use the same resolved dependencies.

```toml
[dependencies]
laravel = { package = "laravel-rust", version = ">=0.3.0, <1.0", default-features = false }
spatie-laravel-package-tools = ">=0.1.8, <1.0"
```

- The default features do not select a database driver.
- Enable `database` for `.migrations(...)` and `.without_migrations()`. The application must select a native database driver on its `laravel` dependency.
- Enable `sqlite` to select the native SQLite driver and migration support together.
- Register providers explicitly with `Application::configure().with_providers(...)`.

For local development, replace the registry dependency with `{ path = "../laravel-package-tools-rust" }`.
