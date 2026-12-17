//! Package behavior through the native application lifecycle.

use laravel::{
    Application,
    config::Env,
    console::{Console, clap},
    container::Inject,
    foundation::ApplicationBuilder,
    prelude::route,
    testing::{MakesConsoleRequests, MakesHttpRequests},
};
use spatie_package_tools::{InstallCommand, Package};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct Options(&'static str);
struct Service(&'static str);

struct First;
struct Second;
struct Hooks;
struct Failing;
struct Resources;
struct Installing;
struct Database;
struct Skipped;
struct Other;

#[derive(clap::Parser)]
#[command(name = "package:inspect")]
struct Inspect;

#[laravel::console::command]
impl Inspect {
    async fn handle(self, service: Inject<Service>, console: &mut Console) {
        console.line(service.0);
    }
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(
                Package::<First>::new("first")
                    .config_defaults(Options("first"))
                    .config_defaults(Options("package"))
                    .command::<Inspect>()
                    .register(|app| {
                        app.singleton(|app| async move {
                            Ok(Service(app.config().section::<Options>().0))
                        });
                    }),
            );
            providers.add(Package::<Second>::new("second").config_defaults(17_u32));
        })
        .with_config(|config, _| {
            assert_eq!(config.section::<Options>().0, "package");
            config.set(Options("application"));
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn it_uses_application_config_when_resolving_a_package_service(app: Application) {
    assert_eq!(*app.config().section::<u32>(), 17);
    app.command("package:inspect")
        .await
        .assert_successful()
        .assert_output_contains("application");
}

#[laravel::test]
async fn it_allows_the_application_to_replace_package_services() {
    let app = configure()
        .with_services(|app| {
            app.instance(Service("application binding"));
        })
        .create();
    app.command("package:inspect")
        .await
        .assert_successful()
        .assert_output_contains("application binding");
}

#[tokio::test]
async fn it_reads_environment_config_and_boots_hooks_in_order() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let first = Arc::clone(&events);
    let second = Arc::clone(&events);
    let last = Arc::clone(&events);
    let app = Application::configure()
        .replace_env(Env::default())
        .with_env("PACKAGE_LABEL", "environment")
        .with_providers(|providers| {
            providers.add(
                Package::<Hooks>::new("hooks")
                    .config(|config, env| {
                        config.set(env.get::<String>("PACKAGE_LABEL").unwrap());
                    })
                    .boot(move |app| {
                        let events = Arc::clone(&first);
                        async move {
                            assert_eq!(app.config().section::<String>(), "environment");
                            events.lock().unwrap().push("first");
                            Ok(())
                        }
                    })
                    .boot(move |_| {
                        let events = Arc::clone(&second);
                        async move {
                            events.lock().unwrap().push("second");
                            Ok(())
                        }
                    }),
            );
        })
        .booted(move |_| async move {
            last.lock().unwrap().push("application");
            Ok(())
        })
        .create();
    app.command("list").await.assert_successful();
    assert_eq!(*events.lock().unwrap(), ["first", "second", "application"]);
}

#[tokio::test]
async fn it_stops_booting_and_reports_the_first_error() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(
                Package::<Failing>::new("failing")
                    .boot(|_| async { Err(std::io::Error::other("broken boot").into()) })
                    .boot(|_| async { panic!("later hook must not execute") }),
            );
        })
        .create();
    app.command("list")
        .await
        .assert_failed()
        .assert_error_output_contains("failing")
        .assert_error_output_contains("broken boot");
    let error = app.boot().await.expect_err("startup must fail");
    assert_eq!(
        error.downcast_ref::<std::io::Error>().unwrap().to_string(),
        "broken boot"
    );
}

/// A package handler stays public so applications can link to it with `route!`.
pub async fn package_status() -> &'static str {
    "package"
}

#[laravel::test]
async fn it_registers_routes_from_final_config_and_renders_embedded_views() -> laravel::Result<()> {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_URL", "https://packages.example")
        .with_providers(|providers| {
            providers.add(
                Package::<Resources>::new("resources")
                    .config_defaults(Options("/from-config"))
                    .views("package", laravel::embed!("tests/views"))
                    .routes(|routing, config| {
                        let path = config.section::<Options>().0;
                        routing.routes(move |route| {
                            route.get(path, package_status);
                        });
                    })
                    .routes(|routing, _| {
                        routing.routes(|route| {
                            route.get("/second", || async { "second" });
                        });
                    }),
            );
        })
        .with_config(|config, _| {
            config.set(Options("/application"));
        })
        .create();
    app.get("/application")
        .await
        .assert_ok()
        .assert_see("package");
    app.get("/second").await.assert_ok().assert_see("second");
    app.get("/from-config").await.assert_not_found();
    app.scope(async || {
        assert_eq!(
            route!(package_status)?,
            "https://packages.example/application"
        );
        let html = laravel::view::view(
            "package::greeting",
            laravel::view::data! { name => "Spatie" },
        )
        .render()?;
        assert_eq!(html.to_string().trim(), "Hello Spatie");
        Ok::<_, laravel::Error>(())
    })
    .await?;
    Ok(())
}

#[tokio::test]
async fn it_allows_the_application_to_replace_package_views() -> laravel::Result<()> {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(
                Package::<Resources>::new("resources")
                    .views("package", laravel::embed!("tests/views")),
            );
        })
        .with_views(|views, _| {
            views.namespace("package", laravel::embed!("tests/overrides"));
        })
        .create();
    app.scope(async || {
        let html = laravel::view::view(
            "package::greeting",
            laravel::view::data! { name => "Spatie" },
        )
        .render()?;
        assert_eq!(html.to_string().trim(), "Override Spatie");
        Ok(())
    })
    .await
}

#[laravel::test]
async fn it_prefers_vendor_view_overrides_and_keeps_other_package_views() -> laravel::Result<()> {
    let directory = tempfile::tempdir()?;
    let overrides = directory.path().join("resources/views/vendor/package");
    std::fs::create_dir_all(&overrides)?;
    std::fs::write(overrides.join("greeting.html"), "Vendor {{ name }}")?;
    let app = Application::configure()
        .for_testing(directory.path())
        .with_providers(|providers| {
            providers.add(
                Package::<Resources>::new("resources")
                    .views("package", laravel::embed!("tests/views")),
            );
        })
        .create();

    app.scope(async || {
        let html = laravel::view::view(
            "package::greeting",
            laravel::view::data! { name => "Spatie" },
        )
        .render()?;
        assert_eq!(html.to_string(), "Vendor Spatie");
        let fallback = laravel::view::view("package::status", ()).render()?;
        assert_eq!(fallback.to_string().trim(), "Package status");
        Ok(())
    })
    .await
}

#[derive(clap::Parser)]
#[command(name = "package:install")]
struct Install {
    #[arg(long)]
    fail: bool,
}

#[laravel::console::command]
impl Install {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        InstallCommand::new("package")
            .step("Prepare", |console| {
                Box::pin(async move {
                    console.line("prepared");
                    Ok(())
                })
            })
            .step("Configure", move |console| {
                Box::pin(async move {
                    if self.fail {
                        return Err(std::io::Error::other("installation rejected").into());
                    }
                    console.line("configured");
                    Ok(())
                })
            })
            .step("Finish", |console| {
                Box::pin(async move {
                    console.line("finished");
                    Ok(())
                })
            })
            .run(console)
            .await
    }
}

#[tokio::test]
async fn it_runs_install_steps_only_on_command_and_stops_on_error() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(Package::<Installing>::new("package").install_command::<Install>());
        })
        .create();
    app.command("list")
        .await
        .assert_successful()
        .assert_output_missing("prepared");
    let success = app.command("package:install").await;
    success.assert_successful();
    assert_eq!(
        success.output().trim(),
        "Prepare\nprepared\nConfigure\nconfigured\nFinish\nfinished\npackage has been installed!"
    );
    app.command("package:install --fail")
        .await
        .assert_failed()
        .assert_output_contains("prepared")
        .assert_error_output_contains("installation rejected")
        .assert_output_missing("Finish")
        .assert_output_missing("has been installed");
}

#[cfg(feature = "database")]
fn package_migrations() -> laravel::db::Migrations {
    spatie_package_tools::migrations!("tests/migrations")
}

#[cfg(feature = "database")]
#[tokio::test]
async fn it_runs_embedded_migrations_only_when_requested_and_only_once() -> laravel::Result<()> {
    let directory = tempfile::tempdir()?;
    let url = format!(
        "sqlite://{}?mode=rwc",
        directory.path().join("package.sqlite").display()
    );
    let app = Application::configure()
        .for_testing(directory.path())
        .with_config(move |config, _| {
            config.database.default = "sqlite".into();
            config.database.add_connection(
                "sqlite",
                laravel::config::database::ConnectionConfig::new(url),
            );
        })
        .with_providers(|providers| {
            providers.add(Package::<Database>::new("database").migrations(package_migrations()));
        })
        .create();
    app.scope(async || {
        assert!(
            !laravel::db::connection("sqlite")?
                .schema()
                .has_table("package_records")
                .await?
        );
        Ok::<_, laravel::Error>(())
    })
    .await?;
    app.command("migrate --force").await.assert_successful();
    app.scope(async || {
        assert!(
            laravel::db::connection("sqlite")?
                .schema()
                .has_table("package_records")
                .await?
        );
        Ok::<_, laravel::Error>(())
    })
    .await?;
    app.command("migrate --force").await.assert_successful();
    Ok(())
}

#[cfg(feature = "database")]
#[tokio::test]
async fn it_skips_only_the_selected_packages_migrations_in_either_builder_order()
-> laravel::Result<()> {
    for skip_first in [false, true] {
        let mut package = Package::<Skipped>::new("skipped")
            .config_defaults(Options("still registered"))
            .command::<Inspect>()
            .register(|app| {
                app.instance(Service(app.config().section::<Options>().0));
            });
        if skip_first {
            package = package.without_migrations();
        }
        package = package
            .migrations(package_migrations())
            .migrations(package_migrations());
        if !skip_first {
            package = package.without_migrations();
        }
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("DB_CONNECTION", "sqlite")
            .with_env("DATABASE_URL", "sqlite::memory:")
            .with_providers(|providers| {
                providers.add(package);
                providers.add(Package::<Other>::new("other").migrations(package_migrations()));
            })
            .with_migrations(spatie_package_tools::migrations!(
                "tests/application_migrations"
            ))
            .create();
        app.command("package:inspect")
            .await
            .assert_successful()
            .assert_output_contains("still registered");
        app.command("migrate --force --no-interaction")
            .await
            .assert_successful();
        app.scope(async || {
            assert!(
                laravel::db::connection("sqlite")?
                    .schema()
                    .has_table("package_records")
                    .await?
            );
            assert!(
                laravel::db::connection("sqlite")?
                    .schema()
                    .has_table("application_records")
                    .await?
            );
            assert_eq!(laravel::db::table("migrations").count().await?, 2);
            Ok::<_, laravel::Error>(())
        })
        .await?;
    }
    Ok(())
}

#[derive(Clone)]
struct Billing(&'static str);

#[derive(Clone)]
struct Reports(&'static str);

struct BillingProvider;

impl laravel::foundation::ServiceProvider for BillingProvider {
    fn providers(&self, providers: &mut laravel::foundation::Providers) {
        providers.add(Package::<Billing>::new("billing").config_defaults(Billing("billing")));
    }
}

struct ReportsProvider;

impl laravel::foundation::ServiceProvider for ReportsProvider {
    fn providers(&self, providers: &mut laravel::foundation::Providers) {
        providers.add(Package::<Reports>::new("reports").config_defaults(Reports("reports")));
    }
}

#[tokio::test]
async fn it_registers_packages_that_two_providers_add() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(BillingProvider);
            providers.add(ReportsProvider);
        })
        .create();

    assert_eq!(app.config().section::<Billing>().0, "billing");
    assert_eq!(app.config().section::<Reports>().0, "reports");
}
