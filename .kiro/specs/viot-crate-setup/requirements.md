# Requirements Document

## Introduction

This document outlines the requirements for setting up a Rust workspace containing three crates: `viot`, `viot-ui`, and `viot-markup`. These crates will be hosted in a single GitHub repository at https://github.com/rlove/viot and published to crates.io to reserve the names.

## Glossary

- **Workspace**: A Rust workspace is a set of packages that share the same Cargo.lock and output directory
- **Crate**: A Rust package that can be compiled and published to crates.io
- **viot**: The main crate in the workspace
- **viot-ui**: A user interface crate in the workspace
- **viot-markup**: A markup-related crate in the workspace
- **Cargo.toml**: The manifest file for Rust packages and workspaces
- **crates.io**: The Rust community's package registry

## Requirements

### Requirement 1

**User Story:** As a Rust developer, I want to create a workspace structure with three crates, so that I can organize related functionality into separate packages.

#### Acceptance Criteria

1. THE Workspace SHALL contain a root Cargo.toml file that defines the workspace members
2. THE Workspace SHALL include three member crates: viot, viot-ui, and viot-markup
3. WHEN the workspace is built, THE Workspace SHALL compile all three crates successfully
4. THE Workspace SHALL use a shared Cargo.lock file for all member crates

### Requirement 2

**User Story:** As a crate author, I want each crate to have proper metadata, so that they can be published to crates.io and reserved.

#### Acceptance Criteria

1. THE viot Crate SHALL include a Cargo.toml with name, version, edition, authors, and repository fields
2. THE viot-ui Crate SHALL include a Cargo.toml with name, version, edition, authors, and repository fields
3. THE viot-markup Crate SHALL include a Cargo.toml with name, version, edition, authors, and repository fields
4. WHEN metadata is queried, THE Workspace SHALL reference the GitHub repository at https://github.com/rlove/viot
5. THE Workspace SHALL use Rust edition 2021 or later for all crates

### Requirement 3

**User Story:** As a crate author, I want each crate to have minimal but valid source code, so that they can be published to crates.io immediately.

#### Acceptance Criteria

1. THE viot Crate SHALL contain a lib.rs file with valid Rust code
2. THE viot-ui Crate SHALL contain a lib.rs file with valid Rust code
3. THE viot-markup Crate SHALL contain a lib.rs file with valid Rust code
4. WHEN cargo check is executed, THE Workspace SHALL report no compilation errors
5. WHEN cargo test is executed, THE Workspace SHALL run successfully

### Requirement 4

**User Story:** As a crate author, I want a README file in the repository, so that visitors understand the purpose of the project.

#### Acceptance Criteria

1. THE Workspace SHALL include a README.md file at the root level
2. THE README.md SHALL describe the purpose of the viot project
3. THE README.md SHALL list all three crates in the workspace
4. THE README.md SHALL include the GitHub repository URL

### Requirement 5

**User Story:** As a crate author, I want a .gitignore file configured for Rust, so that build artifacts are not committed to version control.

#### Acceptance Criteria

1. THE Workspace SHALL include a .gitignore file at the root level
2. THE .gitignore SHALL exclude the target directory
3. THE .gitignore SHALL exclude Cargo.lock for library crates
4. WHEN git status is executed, THE Workspace SHALL not show build artifacts as untracked files

### Requirement 6

**User Story:** As a crate author, I want a manually triggered GitHub Actions workflow to publish crates to crates.io, so that I can release new versions with proper versioning and tagging.

#### Acceptance Criteria

1. THE Workspace SHALL include a GitHub Actions workflow file for publishing crates
2. WHEN the workflow is triggered manually, THE Workflow SHALL accept a version number as input
3. WHEN a version number is provided, THE Workflow SHALL update the version in all Cargo.toml files
4. WHEN the version is updated, THE Workflow SHALL create a git tag with the version number
5. WHEN the tag is created, THE Workflow SHALL publish all three crates to crates.io in the correct order
6. THE Workflow SHALL use a CARGO_REGISTRY_TOKEN secret for authentication with crates.io
7. WHEN publishing fails, THE Workflow SHALL report the error and stop execution
