//! Forgust server: one binary with the api, worker and storage roles (ADR-0012).

// large `json!` literals (the GitLab-shaped objects in `v4`)
#![recursion_limit = "256"]

pub use forgust_server_base::{blob, config, crypto, error, events, languages, render, telemetry, tls};

pub mod api;
pub mod app;
pub mod auth;
pub mod backup;
pub mod ci;
pub mod code_search;
pub mod git_http;
pub mod hooks;
pub mod import;
pub mod jobs;
pub mod lfs;
pub mod mcp;
pub mod oauth;
pub mod pages;
pub mod registry;
pub mod services;
pub mod ssh;
pub mod state;
pub mod v4;
pub mod web;
