use std::{fmt, future::Future, marker::PhantomData, pin::Pin};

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

enum Registration {
    Hook(Register),
    #[cfg(feature = "database")]
    Migrations(laravel::db::Migrations),
}

/// A package definition that is itself a native service provider.
///
/// `P` is a type that the package's crate owns, such as its provider or configuration type.
/// Laravel registers an added provider once per type, so the package's own type keeps it
/// distinct from every other package, whichever provider adds it.
///
/// Hooks accumulate in declaration order within each lifecycle phase. Application
/// configuration and registration still run after all package providers.
#[must_use]
pub struct Package<P> {
    name: &'static str,
    configure: Vec<Configure>,
    register: Vec<Registration>,
    boot: Vec<Boot>,
    #[cfg(feature = "database")]
    skip_migrations: bool,
    package: PhantomData<fn() -> P>,
}

impl<P: 'static> Package<P> {
    /// Start a package definition. The name identifies the package in debug output and boot errors.
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            configure: Vec::new(),
            register: Vec::new(),
            boot: Vec::new(),
            #[cfg(feature = "database")]
            skip_migrations: false,
            package: PhantomData,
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
    pub fn migrations(mut self, migrations: laravel::db::Migrations) -> Self {
        self.register.push(Registration::Migrations(migrations));
        self
    }

    /// Skip all migrations added through [`Self::migrations`], including future additions.
    ///
    /// Other providers and application migrations are unaffected. The application must
    /// supply any missing schema. This works before or after calling [`Self::migrations`].
    #[cfg(feature = "database")]
    pub fn without_migrations(mut self) -> Self {
        self.skip_migrations = true;
        self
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
        self.register.push(Registration::Hook(Box::new(register)));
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

impl<P: 'static> ServiceProvider for Package<P> {
    fn config(&self, config: &mut Config, env: &Env) {
        for configure in &self.configure {
            configure(config, env);
        }
    }

    fn register(&self, app: &mut Registrar) {
        for register in &self.register {
            match register {
                Registration::Hook(hook) => hook(app),
                #[cfg(feature = "database")]
                Registration::Migrations(migrations) => {
                    if !self.skip_migrations {
                        app.migrations().add(migrations.clone());
                    }
                }
            }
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

impl<P> fmt::Debug for Package<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Package")
            .field("name", &self.name)
            .field("package", &std::any::type_name::<P>())
            .finish_non_exhaustive()
    }
}
