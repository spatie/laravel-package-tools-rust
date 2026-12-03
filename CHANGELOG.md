# Changelog

All notable changes to `spatie-laravel-package-tools` will be documented in this file.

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
