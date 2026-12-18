---
title: Testing
weight: 6
---

## Test a package in a native application

Define a fresh application for each integration test in `tests/package.rs`. Use `for_testing` for an isolated testing environment, encryption key and in-memory defaults. Register the provider through the same public entry point that consuming applications use.

```rust
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use spatie_package_tools::Package;

struct MyPackage;

#[derive(Clone)]
struct Options { label: &'static str }

struct Greeting(&'static str);

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(
                Package::<MyPackage>::new("greeting")
                    .config_defaults(Options { label: "package" })
                    .register(|app| {
                        app.singleton(|app| async move {
                            Ok(Greeting(app.config().section::<Options>().label))
                        });
                    }),
            );
        })
        .with_config(|config, _| {
            config.section_mut::<Options>().label = "application";
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn application_configuration_wins(app: Application) {
    let greeting = app.resolve::<Greeting>().await;
    assert_eq!(greeting.0, "application");
}
# tokio::runtime::Runtime::new().unwrap().block_on(async {
#     let app = create();
#     let greeting = app.resolve::<Greeting>().await;
#     assert_eq!(greeting.0, "application");
# });
```

Return a builder from `configure()` so individual tests can add `with_config`, `with_env` or `with_services` overrides before calling `create()`. With a custom builder inside a test, use `#[laravel::test]` without an `Application` argument. Keep direct application construction in tests that exercise lifecycle order or startup failures.

For packages that ship migrations, enable a database driver in dev-dependencies and add `.refresh_database()` to the test builder. Keep a separate test without refreshing when checking that registration alone does not execute migrations. Never share a booted application between tests. If several test files need the same setup, move `configure` and `create` into `tests/common/mod.rs` and use `#[laravel::test(app = common::create)]`.

## Check the package

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo check --locked --no-default-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo doc --locked --no-deps --all-features
cargo package --locked
cargo test --manifest-path tests/nested-providers/Cargo.toml
```

Set `RUSTDOCFLAGS` to `-D warnings` when running the documentation commands. In POSIX shells, prefix each command with `RUSTDOCFLAGS='-D warnings'`. In PowerShell, first run `$env:RUSTDOCFLAGS = '-D warnings'`.

The nested-provider fixture requires Laravel Rust 0.4 and checks that two libraries register distinct packages while a shared package runs once. It has its own manifest so the main suite and documentation examples can still run on Laravel Rust 0.3.

README.md and all Markdown pages in docs/ participate in rustdoc tests. Setup lines prefixed with `# ` compile and execute but are hidden in rendered rustdoc. Assertions check the examples' results.

Check the minimum supported Rust version:

```sh
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --all-targets --all-features
cargo +1.99.0 test --locked --doc --all-features
```

Check security advisories:

```sh
cargo install cargo-audit --locked
cargo audit
```

CI runs stable checks on Linux, macOS and Windows, and the MSRV and audit checks on Linux. An audit requires access to the RustSec advisory database.
