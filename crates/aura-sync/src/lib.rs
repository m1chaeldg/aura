//! Two-way filesystem synchronization and format importers (cURL, Postman, Insomnia, OpenAPI) for Aura.

pub mod environment;
pub mod git;
pub mod importers;
pub mod load_profile;
pub mod sync;
pub mod workspace_manifest;
pub mod workspace_meta;

pub use environment::{
    environment_to_toml, environments_dir, load_environments_from_dir, save_environment_to_dir,
    toml_to_environment, TomlEnvironmentSchema,
};
pub use git::{
    git_checkout_branch, git_commit, git_create_branch, git_diff, git_discard_file, git_init,
    git_pull, git_push, git_stage, git_status, git_unstage, GitBranchInfo, GitCommitInfo,
    GitFileEntry, GitFileStatusKind, GitStatusSnapshot,
};
pub use load_profile::{
    collect_ordered_request_paths, delete_load_profile, list_load_profiles, load_load_profile,
    load_profiles_dir, resolve_workspace_path, save_load_profile, to_workspace_relative_string,
    LoadProfileRequestOverride, LoadTargetScope, WorkspaceLoadProfile,
};
pub use sync::{
    classify_toml_file, classify_toml_str, is_request_file, request_to_toml, toml_to_request,
    TomlFileKind, TomlRequestSchema,
};
pub use workspace_manifest::{
    create_collection_dir, is_workspace_manifest_path, link_collection_dir, list_workspaces_in_dir,
    load_workspace_manifest, sanitize_workspace_filename, save_workspace_manifest,
    workspace_manifest_filename, wrap_legacy_folder_as_manifest, WORKSPACE_MANIFEST_SUFFIX,
};
pub use workspace_meta::{WorkspaceMetadata, WorkspaceOrderItem};
