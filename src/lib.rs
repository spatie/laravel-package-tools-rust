#![doc = include_str!("../README.md")]

mod install;
mod package;

pub use install::InstallCommand;
pub use package::Package;

/// Embed a migration directory with expression syntax on Laravel Rust 0.1 and 0.2.
///
/// The 0.1 macro emits migration types supported by both framework versions.
/// Keep using the native module-level macro in applications targeting only 0.2.
#[cfg(feature = "database")]
pub use laravel_rust_database_macros::migrations;

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
