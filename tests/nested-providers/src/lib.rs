//! Nested providers require Laravel Rust 0.4; the package also supports 0.3.

#[cfg(test)]
mod tests {
    use laravel::{
        Application,
        foundation::{Providers, ServiceProvider},
    };
    use spatie_package_tools::Package;

    #[derive(Clone)]
    struct Billing(&'static str);

    #[derive(Clone)]
    struct Reports(&'static str);

    struct BillingProvider;

    impl ServiceProvider for BillingProvider {
        fn providers(&self, providers: &mut Providers) {
            providers.add(Package::<Billing>::new("billing").config_defaults(Billing("billing")));
        }
    }

    struct ReportsProvider;

    impl ServiceProvider for ReportsProvider {
        fn providers(&self, providers: &mut Providers) {
            providers.add(Package::<Reports>::new("reports").config_defaults(Reports("reports")));
            providers.add(Package::<Billing>::new("billing").config_defaults(Billing("duplicate")));
        }
    }

    #[tokio::test]
    async fn it_registers_distinct_nested_packages_and_deduplicates_shared_packages() {
        let app = Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(BillingProvider);
                providers.add(ReportsProvider);
            })
            .create();

        assert_eq!(
            app.config().get::<Billing>().map(|value| value.0),
            Some("billing")
        );
        assert_eq!(
            app.config().get::<Reports>().map(|value| value.0),
            Some("reports")
        );
    }
}
