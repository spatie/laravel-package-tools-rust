use std::{fmt, future::Future, pin::Pin};

use laravel::{
    config::{Config, Env},
    console::Command,
    container::{Container, Registrar},
    foundation::ServiceProvider,
    view::ViewSource,
};

type Configure = Box<dyn Fn(&mut Config, &Env) + Send + Sync>;
type Register = Box<dyn Fn(&mut Registrar) + Send + Sync>;
type Boot = Box<
    dyn Fn(Container) -> Pin<Box<dyn Future<Output = laravel::Result<()>> + Send>> + Send + Sync,
>;

/// A package definition that is itself a native service provider.
///
/// Hooks accumulate in declaration order within each lifecycle phase. Application
/// configuration and registration still run after all package providers.
#[must_use]
pub struct Package {
    name: &'static str,
    configure: Vec<Configure>,
    register: Vec<Register>,
    boot: Vec<Boot>,
}

impl Package {
    /// Start a package definition. The name identifies the package in debug output and boot errors.
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            configure: Vec::new(),
            register: Vec::new(),
            boot: Vec::new(),
        }
    }

    /// Set a typed section before the application's configuration overrides it.
    pub fn config_defaults<T: Clone + Send + Sync + 'static>(self, defaults: T) -> Self {
        self.config(move |config, _| {
            config.set(defaults.clone());
        })
    }

    /// Configure defaults from the environment during the native config phase.
    pub fn config(mut self, configure: impl Fn(&mut Config, &Env) + Send + Sync + 'static) -> Self {
        self.configure.push(Box::new(configure));
        self
    }

    /// Register a typed console command.
    pub fn command<C: Command>(self) -> Self {
        self.register(|app| {
            app.commands().add::<C>();
        })
    }

    /// Register the package's typed install command.
    ///
    /// The command owns its clap name and arguments and can run an [`InstallCommand`](crate::InstallCommand) plan.
    /// Installation never runs during application boot.
    pub fn install_command<C: Command>(self) -> Self {
        self.command::<C>()
    }

    /// Register embedded migrations without executing them. Requires `database`.
    ///
    /// In the crate calling `laravel::db::migrations!`, add
    /// `println!("cargo:rerun-if-changed=migrations");` to `build.rs`, using the
    /// same directory as the macro, so Cargo notices added or renamed migrations.
    #[cfg(feature = "database")]
    pub fn migrations(self, migrations: laravel::db::Migrations) -> Self {
        self.register(move |app| {
            app.migrations().add(migrations.clone());
        })
    }

    /// Register namespaced views, preferably embedded with `laravel::embed!`.
    pub fn views(self, namespace: &'static str, source: impl Into<ViewSource>) -> Self {
        let source = source.into();
        self.register(move |app| {
            app.views().namespace(namespace, source.clone());
        })
    }

    /// Configure native routing during registration, with the final configuration.
    pub fn routes(
        self,
        routes: impl Fn(&mut laravel::routing::Routing, &Config) + Send + Sync + 'static,
    ) -> Self {
        self.register(move |app| {
            let config = app.config().clone();
            routes(app.routing(), &config);
        })
    }

    /// Add native service bindings or configure any registrar subsystem.
    pub fn register(mut self, register: impl Fn(&mut Registrar) + Send + Sync + 'static) -> Self {
        self.register.push(Box::new(register));
        self
    }

    /// Check services and configuration after all services have registered.
    ///
    /// Initialize services in their lazy factories instead. The container is a shared
    /// handle. An error stops subsequent hooks and startup, with package-name context
    /// that preserves the original error type for downcasting.
    pub fn boot<F, Fut>(mut self, boot: F) -> Self
    where
        F: Fn(Container) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<()>> + Send + 'static,
    {
        self.boot.push(Box::new(move |app| Box::pin(boot(app))));
        self
    }
}

impl ServiceProvider for Package {
    fn config(&self, config: &mut Config, env: &Env) {
        for configure in &self.configure {
            configure(config, env);
        }
    }

    fn register(&self, app: &mut Registrar) {
        for register in &self.register {
            register(app);
        }
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        for boot in &self.boot {
            boot(app.clone()).await.map_err(|error| {
                error.context(format!("booting package `{}` failed", self.name))
            })?;
        }
        Ok(())
    }
}

impl fmt::Debug for Package {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Package")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}
