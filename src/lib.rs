#![doc = include_str!("../README.md")]

mod install;
mod package;

pub use install::InstallCommand;
pub use package::Package;

#[cfg(feature = "database")]
#[doc(hidden)]
pub use laravel_rust_database_macros::migrations as __migrations;

#[cfg(feature = "database")]
#[doc(hidden)]
pub use laravel_rust_database_macros_compat::migrations as __expression_migrations;

/// Embed migrations using expression syntax on Laravel Rust 0.1 and 0.2,
/// or module-level `fn name = "directory"` syntax on Laravel Rust 0.2.
#[cfg(feature = "database")]
#[macro_export]
macro_rules! migrations {
    ($directory:literal) => {
        $crate::__expression_migrations!($directory)
    };
    ($visibility:vis fn $name:ident = $directory:literal) => {
        $crate::__migrations!($visibility fn $name = $directory);
    };
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
