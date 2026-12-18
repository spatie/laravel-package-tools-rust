# Changelog

All notable changes to `spatie-laravel-package-tools` will be documented in this file.

## 0.1.10 - 2026-12-18

- Fix packages silently missing when multiple libraries register them through Laravel Rust 0.4's nested providers.
- Breaking change: construct packages with a crate-owned type, `Package::<MyPackage>::new("my-package")`, and update concrete return types to `Package<MyPackage>`. Reuse an existing configuration or provider type, or define a marker. Each package needs its own type; nested registrations of the same package still run once.
- Test distinct nested packages and shared-package deduplication through a native application.
- Thanks to Ngô Quốc Đạt (@datlechin) for reporting and fixing the provider identity collision in #17 and #18.

## 0.1.9 - 2026-12-16

- Allow database macros 0.4, so applications on Laravel Rust 0.4 no longer compile two versions of them.
- Retain Laravel Rust 0.3 support and test 0.4 explicitly.
- Update dependencies.
- Thanks to Mohamed Elkmeshi (@MElkmeshi) for Laravel Rust 0.4 support.

## 0.1.8 - 2026-12-09

- Support Laravel Rust 0.3 migrations and require Laravel Rust 0.3 or later.
- Update yanked lockfile dependencies.
- Thanks to Mohamed Elkmeshi (@MElkmeshi) for the Laravel Rust 0.3 migration support.

## 0.1.7 - 2026-12-07

- Support database-macros 0.2 module-level migrations while preserving expression migrations and Laravel Rust 0.1 compatibility.

## 0.1.6 - 2026-12-04

- Add `spatie_package_tools::migrations!` for packages supporting both Laravel Rust 0.1 and 0.2, retaining the expression syntax without raising the Laravel minimum.
- Test migrations and provider behavior against Laravel Rust 0.1.0, 0.1.6 and the newest published framework version.
- Verify release archives with SQLite enabled.

## 0.1.5 - 2026-12-03

- Add `Package::without_migrations()` to skip this package's bundled migrations without disabling its other registrations or changing public configuration structs.
- Preserve auto-registration by default and registration hook order. Applications opting out own all required schema, including future changes.
- Thanks to MElkmeshi for reporting the existing-table collision in Activitylog #13 and Media Library #20.

## 0.1.4 - 2026-12-03

- Accept Laravel Rust releases from 0.1.0 up to, but not including, 1.0 instead of restricting applications to one 0.x minor series.
- Verify the provider lifecycle on Laravel Rust 0.1.0 and 0.1.5.
- Update the yanked pin-project-lite lockfile dependency.

## 0.1.3 - Unreleased

- Allow Laravel Rust 0.1.4 and subsequent compatible patches, including its native CSP nonce APIs.
- Verify the existing provider, configuration, routes, views and migration tests against Laravel 0.1.4.

## 0.1.2 - 2026-12-01

- Identify the declared package in boot failures using native error context, preserving the original error type and stopping later hooks.
- Document derived config discovery, embedded and overridable assets, feature selection and the native registrar builders from Laravel's package guide.
- Keep the existing public provider API and v1 documentation structure.

## 0.1.1 - 2026-12-01

- Document migration directory watches and watch this package's test migrations for rebuilds.
- Show native package test applications, public named routes and per-template vendor view overrides.
- Verify application configuration and service overrides with native package tests, named route URLs and vendor view fallback behavior.
- Keep the public API and provider lifecycle unchanged.

## 0.1.0

- Keep the public API unchanged while separating package registration and installation internals.
- Expand executable examples and exercise configured routes through native HTTP requests.
- Add a native package provider builder and explicit installation steps.
