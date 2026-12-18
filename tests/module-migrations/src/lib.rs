#[cfg(test)]
mod tests {
    use laravel::Application;
    use laravel::testing::MakesConsoleRequests;
    use spatie_package_tools::Package;

    struct ModuleMigrations;

    spatie_package_tools::migrations!(pub fn migrations = "../migrations");

    #[tokio::test]
    async fn module_migrations_create_the_packages_table() -> laravel::Result<()> {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("DB_CONNECTION", "sqlite")
            .with_env("DATABASE_URL", "sqlite::memory:")
            .with_providers(|providers| {
                providers.add(Package::<ModuleMigrations>::new("module-migrations").migrations(migrations()));
            })
            .create();
        app.command("migrate --force").await.assert_successful();
        app.scope(async || {
            assert!(
                laravel::db::connection("sqlite")?
                    .schema()
                    .has_table("package_records")
                    .await?
            );
            Ok(())
        })
        .await
    }
}
