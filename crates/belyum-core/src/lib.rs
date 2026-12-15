//! Shared types and lifecycle contracts for Belyum.

/// Belyum project version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Host launcher compatibility target.
pub const STARLING_TARGET: &str = "0.9.2";

/// Identifies the kind of package Belyum is allowed to handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageKind {
    /// A Java mod package handled by Belyum.
    BelyumJava,
    /// A native Horizon package owned by Starling's existing loader.
    StarlingNative,
    /// A package whose format is not recognized.
    Unknown,
}
