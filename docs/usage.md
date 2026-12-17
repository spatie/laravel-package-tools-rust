---
title: Usage
weight: 4
---

## Configuration and services

Return a provider from a function. Configuration is typed, and the application can replace defaults before services register:

```rust
use laravel::foundation::ServiceProvider;
use spatie_package_tools::Package;

struct MyPackage;

#[derive(Clone)]
struct Options { enabled: bool }

fn service_provider() -> impl ServiceProvider {
    Package::<MyPackage>::new("my-package")
        .config_defaults(Options { enabled: true })
        .register(|app| {
            app.singleton(|app| async move {
                Ok(app.config().section::<Options>().clone())
            });
        })
}

let app = laravel::Application::configure()
    .replace_env(laravel::config::Env::default())
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| { config.set(Options { enabled: false }); })
    .create();
assert!(!app.config().section::<Options>().enabled);
```

- Config sections passed to `.config_defaults(...)` must implement `Clone + Send + Sync + 'static`.
- Each call adds a config hook. Later values of the same type replace earlier ones.
- The application can override package sections in `with_config` and bindings in `with_services`.
- There is no configuration file to publish.

For environment-backed settings, derive Laravel's `Section` and discover the package's sections during `.config(...)`:

```rust
use laravel::config::Section;
use spatie_package_tools::Package;

struct MyPackage;

#[derive(Clone, Debug, Section)]
pub struct Options {
    #[env("PACKAGE_ENABLED", default = true)]
    pub enabled: bool,
}

let provider = Package::<MyPackage>::new("my-package")
    .config(|config, env| {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    });
# let app = laravel::Application::configure()
#     .for_testing(env!("CARGO_MANIFEST_DIR"))
#     .with_env("PACKAGE_ENABLED", "false")
#     .with_providers(|providers| { providers.add(provider); })
#     .create();
# assert!(!app.config().section::<Options>().enabled);
```

Call `env!("CARGO_CRATE_NAME")` in the package that defines the sections, not in package tools or the consuming application. Packages must opt into discovery; Laravel only discovers the application's sections automatically. The application can change one setting with `config.section_mut::<Options>().enabled = false` in `with_config`. Derived sections also record malformed environment values as startup errors instead of silently ignoring them.

Use `.config_defaults(...)` for values constructed in Rust. When deriving `Section` does not fit a custom configuration type, `.config(...)` can construct it and call `config.set(...)` directly.

## The package's own type

A package carries a type that its crate owns, such as its configuration or provider type: `Package::<MyPackage>::new("my-package")`. Laravel registers a provider that another provider adds once per type, so the package's own type keeps it distinct from every other package. Two libraries that each add their package from their own provider's `providers` hook both register, and adding one library's package twice registers it once.

```rust
use laravel::foundation::{Providers, ServiceProvider};
use spatie_package_tools::Package;

#[derive(Clone)]
struct Billing { enabled: bool }

#[derive(Clone)]
struct Reports { enabled: bool }

struct BillingLibrary;

impl ServiceProvider for BillingLibrary {
    fn providers(&self, providers: &mut Providers) {
        providers.add(Package::<Billing>::new("billing").config_defaults(Billing { enabled: true }));
    }
}

struct ReportsLibrary;

impl ServiceProvider for ReportsLibrary {
    fn providers(&self, providers: &mut Providers) {
        providers.add(Package::<Reports>::new("reports").config_defaults(Reports { enabled: true }));
    }
}

let app = laravel::Application::configure()
    .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(BillingLibrary);
        providers.add(ReportsLibrary);
    })
    .create();
assert!(app.config().section::<Billing>().enabled);
assert!(app.config().section::<Reports>().enabled);
```

## Commands

- Register commands by type with `.command::<YourCommand>()`.
- Define names and arguments using the native `#[console::command]` macro and clap.
- Add `clap = { version = "4", features = ["derive"] }` to the package's dependencies when defining commands.
- Repeated registrations follow the framework's last-registration-wins behavior.

```rust
use laravel::console::{Console, clap};
use spatie_package_tools::Package;

struct MyPackage;

#[derive(clap::Parser)]
#[command(name = "package:greet")]
struct Greet { name: String }

#[laravel::console::command]
impl Greet {
    async fn handle(self, console: &mut Console) {
        console.line(format!("Hello {}", self.name));
    }
}

let provider = Package::<MyPackage>::new("my-package").command::<Greet>();
# use laravel::testing::MakesConsoleRequests;
# let app = laravel::Application::configure()
#     .replace_env(laravel::config::Env::default())
#     .with_providers(|providers| { providers.add(provider); })
#     .create();
# tokio::runtime::Runtime::new().unwrap().block_on(async {
#     app.command("package:greet Rust").await.assert_successful().assert_output_contains("Hello Rust");
# });
```

## Migrations

- Enable the `database` feature and select a driver in your application's `laravel` dependency, or enable `sqlite` for SQLite.
- Pass `spatie_package_tools::migrations!("migrations")` to `.migrations(...)`. This macro resolves the directory in the calling package and embeds its migrations in the binary. It also accepts Laravel Rust's module-level form, `spatie_package_tools::migrations!(fn migrations = "migrations");`.
- Applications can use Laravel Rust's native module-level declaration, `laravel::db::migrations!(fn migrations = "migrations");`, then pass `migrations()` to `.migrations(...)`.
- Each migration's `migrate` takes `&mut laravel::db::Transaction<'_>` (or `&laravel::db::Connection` to run without a transaction).
- Migrations register with the application in native name order.
- Registration does not execute SQL.
- The operator runs the application's `migrate` command explicitly.
- Migration names must be unique across all packages and the application.

### Letting the application own the schema

Return `Package` from your package's provider function so applications can opt out:

```rust
# #[cfg(feature = "database")]
# {
use spatie_package_tools::Package;

struct MyPackage;

fn service_provider() -> Package {
    Package::<MyPackage>::new("my-package")
}

let provider = service_provider().without_migrations();
# let _ = provider;
# }
```

With the `database` feature enabled, `.without_migrations()` skips all sets added through
`.migrations(...)`, including future bundled migrations. It works before or after those calls.
Configuration, services, commands, views and boot hooks still register. Other providers and
application migrations are unaffected. Migrations registered manually inside `.register(...)`
remain the responsibility of that hook; use `.migrations(...)` for bundled migrations.

Auto-registration stays enabled by default. Unlike PHP's published migration files, Rust
migrations are embedded in the crate. An application keeping an existing database can skip
the bundled migrations and manage its schema itself. The application must supply any missing
tables and columns; opting out does not validate or upgrade an existing schema.

Add a directory watch to the **package's** `build.rs`, using the same path you pass to `migrations!`:

```rust
fn main() {
    println!("cargo:rerun-if-changed=migrations");
}
```

If a build script already exists, add the `println!` to its `main` function. This tells Cargo to rebuild when migrations are added, removed or renamed. Package tools cannot watch another crate's source directory at runtime. Package migrations are embedded at compile time; registration never runs them during boot.

## Views and routes

- Pass `laravel::embed!("resources/views")` to `.views("my-package", ...)`.
- Render with the native name `my-package::view-name`.
- To override one template, the application adds `resources/views/vendor/my-package/view-name.html`. Laravel checks that file before the embedded template; other package views keep their defaults.
- The application can replace the entire namespace in `with_views` instead.
- Directory sources are also accepted, but relative paths resolve against the application, not the package's source tree.

Use the native routing builder inside `.routes(...)`. Make named handlers public and re-export them if their module is private, so consuming applications can link to them with `route!(your_package::status)?`. Import `route` from `laravel::prelude`:

```rust
use laravel::prelude::route;
use spatie_package_tools::Package;

struct MyPackage;

pub async fn status() -> &'static str {
    "ok"
}

let provider = Package::<MyPackage>::new("status")
    .routes(|routing, _config| {
        routing.api(|route| { route.get("/package-status", status); });
    });
# use laravel::testing::MakesHttpRequests;
# let app = laravel::Application::configure()
#     .for_testing(env!("CARGO_MANIFEST_DIR"))
#     .with_env("APP_URL", "https://packages.example")
#     .with_providers(|providers| { providers.add(provider); })
#     .create();
# tokio::runtime::Runtime::new().unwrap().block_on(async {
#     app.get("/api/package-status").await.assert_ok().assert_see("ok");
#     app.scope(async || {
#         assert_eq!(route!(status).unwrap(), "https://packages.example/api/package-status");
#     }).await;
# });
```

- Routes see final configuration. Each routes call adds registrations.
- Authentication and middleware remain explicit native routing decisions.

## Assets and other registrations

Use `.register(|app| { ... })` for Laravel's native builders. No additional package-tools wrapper is needed:

- Register assets with `app.routing().assets("my-package", laravel::embed!("public"))`. Reference them with `vendor_asset` so URLs include the content hash. Applications override individual files under `public/vendor/my-package/`.
- Build Vite assets before `cargo publish`, embed the built directory and include it explicitly in Cargo's package file list, even when Git ignores it. Applications should not need Node or access to your package's source tree.
- Add middleware through `app.middleware()` using final settings from `app.config()`. Applications can remove package middleware in their `with_middleware` callback.
- Discover attributed services, listeners, command functions and scheduled tasks with `app.discover(env!("CARGO_CRATE_NAME"))`. Config section discovery is separate and belongs in `.config(...)`.
- Register schedules and ticks with `app.schedule()` and `app.ticks()`. Map domain errors and attach custom tracing layers with `app.errors()` and `app.logging()`.
- Register custom drivers through the native subsystem builders. Authentication guards belong to the application, not package providers.

Keep `laravel-rust` default features disabled. Enable only package-required features such as `database`, and put test-only database drivers or MiniJinja support in dev-dependencies. An application's view engine can render embedded package views without forcing a production MiniJinja dependency.

Run `cargo package --list` before publishing. Confirm that every embedded view, asset and migration is present and that build dependencies such as `node_modules/` are absent. Laravel serves embedded resources directly; there is no PHP-style config, view or asset publishing step.

## Lifecycle hooks

- All provider config hooks run before application configuration.
- All registration hooks run after configuration and before application registration callbacks.
- `.register(...)` accepts the native registrar. Use it for lazy bindings, events, schedules, assets or `app.discover(env!("CARGO_CRATE_NAME"))`.
- `.boot(|app| async move { ... })` receives a shared container handle after registration. Reserve it for startup checks. An error stops startup and later boot hooks, and identifies the package by the name passed to `Package::new`.
- Repeated hooks accumulate in declaration order within each phase, even when builder calls from different phases are interleaved.
- Resolve dependencies in service factories rather than during registration.
- Boot hooks and install steps return `laravel::Result<()>`. Boot failures gain native error context without erasing the original error type or cause. Install steps propagate errors unchanged. Callers retain the framework's error reporting and downcasting.

See [install commands](install-commands.md) for explicit setup workflows.
