#![doc = include_str!("../README.md")]

mod install;
mod package;

pub use install::InstallCommand;
pub use package::{Package, PackageProvider};

#[cfg(feature = "database")]
#[doc(hidden)]
pub use laravel_rust_database_macros::migrations as __migrations;

/// Embed migrations using expression syntax, or module-level
/// `fn name = "directory"` syntax.
#[cfg(feature = "database")]
#[macro_export]
macro_rules! migrations {
    ($directory:literal) => {{
        $crate::__migrations!(fn __package_migrations = $directory);
        __package_migrations()
    }};
    ($visibility:vis fn $name:ident = $directory:literal) => {
        $crate::__migrations!($visibility fn $name = $directory);
    };
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
