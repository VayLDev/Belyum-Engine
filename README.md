# Belyum Engine

**Belyum** is an independent Java mod-loader project for Starling Launcher, targeting the Starling **v0.9.2** / Horizon runtime.

- **Project version:** 1.1.0
- **Version scheme:** generation.patch.preview
- **Initial compatibility target:** Fabric-style Java mod APIs, implemented incrementally
- **Host integration:** internal Rust/JNI components integrated into Starling; Belyum is not a standalone APK or game

## Project status

> Early architecture scaffold. The runtime, Fabric compatibility layer, and Starling integration are not implemented yet.

## Goals

1. Define and validate a dedicated Belyum Java-mod package profile.
2. Embed a suitable JVM runtime in the existing Android host environment.
3. Provide a Rust-to-JVM bridge with explicit lifecycle and thread boundaries.
4. Implement a staged Fabric compatibility API for Horizon.
5. Preserve Starling's existing native-mod loading path.

## Package compatibility

Starling already uses `.hnmod` for its native-mod workflow. Belyum must not hijack or reinterpret existing native packages. The eventual importer must identify the package format using an explicit, versioned Belyum discriminator and safely reject unknown or malformed packages.

The exact package envelope and import integration are pending source-level verification against Starling v0.9.2.

## Architecture

- `belyum-core`: shared types, lifecycle, errors, and compatibility metadata.
- `belyum-package`: package manifest parsing and validation.
- `belyum-runtime`: embedded JVM lifecycle and class loading (planned).
- `belyum-fabric`: staged Fabric API compatibility (planned).
- `belyum-bridge`: JNI/FFI boundary between Rust and Java (planned).
- `belyum-security`: permissions and resource policies (planned).

## Compatibility policy

A JVM by itself does not make arbitrary Fabric mods compatible with Horizon. Mods that depend on Minecraft Java internals, mixins, rendering internals, or unsupported Fabric APIs require explicit compatibility implementations. Compatibility will be documented per API rather than advertised as universal.

## Development

The Rust workspace is the native foundation. Java bootstrap and adapter modules will be added once the Android-compatible JVM distribution and its licensing/runtime constraints are verified.

## License

License selection is intentionally pending. No third-party runtime or upstream code is bundled until its license and redistribution requirements have been reviewed.
