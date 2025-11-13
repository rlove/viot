# Design Document: viot Rust Workspace

## Overview

This design outlines the structure and implementation approach for creating a Rust workspace containing three crates: `viot`, `viot-ui`, and `viot-markup`. The workspace will use Cargo's workspace feature to manage multiple related packages in a single repository, allowing for shared dependencies and coordinated versioning.

## Architecture

### Workspace Structure

```
viot/
├── Cargo.toml          # Workspace root manifest
├── Cargo.lock          # Shared lock file
├── README.md           # Project documentation
├── .gitignore          # Git ignore rules
├── viot/               # Main crate
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs
├── viot-ui/            # User interface crate
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs
└── viot-markup/        # Markup crate
    ├── Cargo.toml
    └── src/
        └── lib.rs
```

### Design Decisions

1. **Workspace Organization**: Using a Cargo workspace allows all three crates to share a single `Cargo.lock` file and `target` directory, simplifying dependency management and reducing build times.

2. **Crate Naming Convention**: The naming follows a hierarchical pattern where `viot` is the main crate, and `viot-ui` and `viot-markup` are specialized sub-crates. This makes the relationship clear to users.

3. **Minimal Initial Implementation**: Each crate will start with a minimal library implementation to allow immediate publication to crates.io for name reservation.

4. **Version Strategy**: All crates will start at version 0.0.1, which is appropriate for initial name reservation and follows semantic versioning conventions. The 0.0.x series indicates early development.

## Components and Interfaces

### Root Workspace (Cargo.toml)

The root `Cargo.toml` defines the workspace and shared metadata:

```toml
[workspace]
members = ["viot", "viot-ui", "viot-markup"]
resolver = "2"

[workspace.package]
version = "0.0.1"
edition = "2021"
authors = ["Robert Love"]
repository = "https://github.com/rlove/viot"
license = "MIT"
```

### viot Crate

The main crate that serves as the entry point for the project.

**Cargo.toml**:

```toml
[package]
name = "viot"
version.workspace = true
edition.workspace = true
authors.workspace = true
repository.workspace = true
license.workspace = true
description = "Main viot library"

[dependencies]
```

**lib.rs**: Minimal library with a placeholder function and documentation.

### viot-ui Crate

A crate focused on user interface functionality.

**Cargo.toml**:

```toml
[package]
name = "viot-ui"
version.workspace = true
edition.workspace = true
authors.workspace = true
repository.workspace = true
license.workspace = true
description = "User interface functionality for viot"

[dependencies]
```

**lib.rs**: Minimal library with UI-related placeholder.

### viot-markup Crate

A crate focused on markup-related functionality.

**Cargo.toml**:

```toml
[package]
name = "viot-markup"
version.workspace = true
edition.workspace = true
authors.workspace = true
repository.workspace = true
license.workspace = true
description = "Markup functionality for viot"

[dependencies]
```

**lib.rs**: Minimal library with markup-related placeholder.

## Data Models

No complex data models are required for the initial setup. Each crate will contain:

- Basic module structure
- Placeholder functions with documentation
- Unit tests to verify compilation

## Error Handling

For the initial setup:

- Compilation errors will be caught by `cargo check`
- Build errors will be caught by `cargo build`
- Test failures will be caught by `cargo test`

No custom error types are needed at this stage.

## Testing Strategy

### Build Verification

- Run `cargo check` to verify all crates compile without errors
- Run `cargo build` to ensure successful compilation
- Run `cargo test` to verify test infrastructure works

### Workspace Validation

- Verify workspace members are correctly recognized
- Ensure shared dependencies resolve correctly
- Confirm all crates can be built together

### Publication Readiness

- Verify all required metadata fields are present
- Check that crate names are available on crates.io
- Ensure README and documentation are in place

## CI/CD Pipeline

### GitHub Actions Workflow

A manually triggered workflow for publishing crates to crates.io:

**Location**: `.github/workflows/publish.yml`

**Workflow Design**:

1. **Trigger**: Manual workflow dispatch with version input
2. **Version Update**: Use `cargo-edit` or sed to update version in workspace Cargo.toml
3. **Git Operations**:
   - Commit version changes
   - Create and push git tag (e.g., `v0.1.0`)
4. **Publishing Order**:
   - Publish `viot-markup` (no dependencies)
   - Publish `viot` first (will depend on viot-markup)
   - Publish `viot-ui` (will depend on viot)
5. **Authentication**: Use `CARGO_REGISTRY_TOKEN` secret stored in GitHub repository settings

**Key Features**:

- Dry-run option to test publishing without actually publishing
- Validation step to ensure version doesn't already exist
- Automatic retry logic for transient failures
- Clear error reporting for debugging

**Required Secrets**:

- `CARGO_REGISTRY_TOKEN`: Token from crates.io for authentication

**Workflow Inputs**:

- `version`: The semantic version to publish (e.g., "0.0.1", "0.1.0")
- `dry-run`: Boolean flag to test without publishing (optional)

## Implementation Notes

1. **Rust Edition**: Using edition 2021 for modern Rust features and best practices
2. **License**: Dual-licensed under MIT/Apache-2.0, which is standard for Rust projects
3. **Documentation**: Each crate should include basic module-level documentation
4. **Git Configuration**: Standard Rust .gitignore to exclude build artifacts
5. **Future Extensibility**: The workspace structure allows easy addition of more crates if needed
6. **Publishing Strategy**: Manual workflow dispatch allows controlled releases with proper versioning
7. **Token Security**: CARGO_REGISTRY_TOKEN must be added to GitHub repository secrets before first publish
