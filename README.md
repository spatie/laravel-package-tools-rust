# Tools for creating Rust packages

Define a package in one service provider. Register typed configuration, migrations, commands, views and routes, with application overrides and explicit installation steps.

The native registrar remains available for middleware, embedded assets, discovery, schedules, error handling and logging. Boot failures name the package while preserving the original error type. See the [usage guide](https://spatie.be/docs/laravel-package-tools-rust/v1/usage) for Laravel's package conventions, environment-backed sections and resource overrides.

```rust
use laravel::foundation::ServiceProvider;
use spatie_package_tools::Package;

struct MyPackage;

#[derive(Clone, Default)]
struct PackageConfig { enabled: bool }

fn service_provider() -> impl ServiceProvider {
    Package::<MyPackage>::new("my-package")
        .config_defaults(PackageConfig::default())
}

let app = laravel::Application::configure()
    .with_providers(|providers| { providers.add(service_provider()); })
    .with_config(|config, _| { config.set(PackageConfig { enabled: true }); })
    .create();

assert!(app.config().section::<PackageConfig>().enabled);
```

## Support us

[<img src="https://spatie.be/github-ad-image/laravel-package-tools-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/laravel-package-tools-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/laravel-package-tools-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-laravel-package-tools
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [Original package contributors](https://github.com/spatie/laravel-package-tools/graphs/contributors)
- [All Contributors](https://github.com/spatie/laravel-package-tools-rust/graphs/contributors)

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
