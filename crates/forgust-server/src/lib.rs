//! Forgust server: one binary with the api, worker and storage roles (ADR-0012).

pub use forgust_server_core::{
    auth, backup, ci, code_search, git_http, hooks, import, jobs, lfs, oauth, pages, registry, services, ssh, state,
};

pub use forgust_server_core::{blob, config, crypto, error, events, languages, render, telemetry, tls};

pub mod api;
pub mod app;
pub mod mcp;
pub use forgust_api_v4 as v4;
pub mod web;
