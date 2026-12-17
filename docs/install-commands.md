---
title: Install commands
weight: 5
---

An install command belongs to the package. Define a typed native command and register it with `.install_command::<Install>()`. Its clap definition owns the name and options; package tools does not infer a name or install providers into application source files.

Use `InstallCommand` to run named asynchronous steps in order:

```rust
use laravel::console::{Console, clap};
use spatie_package_tools::{InstallCommand, Package};

struct MyPackage;

#[derive(clap::Parser)]
#[command(name = "my-package:install")]
struct Install;

#[laravel::console::command]
impl Install {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        InstallCommand::new("my-package")
            .step("Welcome", |console| Box::pin(async move {
                console.line("Installing my-package");
                Ok(())
            }))
            .step("Application", |console| Box::pin(async move {
                console.line(format!("Application: {}", laravel::config::config().app.name));
                Ok(())
            }))
            .run(console)
            .await
    }
}

let app = laravel::Application::configure()
    .replace_env(laravel::config::Env::default())
    .with_providers(|providers| {
        providers.add(Package::<MyPackage>::new("my-package").install_command::<Install>());
    })
    .create();
# use laravel::testing::MakesConsoleRequests;
# let runtime = tokio::runtime::Runtime::new().unwrap();
# runtime.block_on(async { app.command("my-package:install").await.assert_successful().assert_output_contains("Application: Laravel").assert_output_contains("my-package has been installed!"); });
```

- Registration and application boot never run installation steps.
- Each step receives the native console, including its prompt and non-interactive behavior.
- Steps run inside the command's application context, so they can resolve services through native APIs.
- The first error propagates unchanged and prevents later steps and the completion message.
- Earlier successful steps are not rolled back. Make retryable steps idempotent where possible.
- Destructive actions and migrations must be explicit decisions in your command, with appropriate confirmation or flags. No migration, resource overwrite or network request is added automatically.
