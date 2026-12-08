//! Project and namespace lookup, authorization and pagination shared by HTTP handlers.

pub mod dto;

use forgust_db::namespaces::Namespace;
use forgust_db::projects::Project;
use serde::Deserialize;

use crate::auth::Principal;
use crate::auth::authz::{GroupAction, ProjectAction, require_group, require_project};
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

/// `{id}` path segments accept a numeric ID or a URL-encoded full path.
pub async fn load_project(state: &AppState, id: &str) -> ApiResult<Project> {
    if let Ok(n) = id.parse::<i64>() {
        return forgust_db::projects::find(&state.db, n).await?.ok_or(ApiError::NotFound);
    }
    // by its path in one query; an old path (renamed, moved) through its redirect
    if let Some(p) = forgust_db::projects::find_by_path(&state.db, id).await? {
        return Ok(p);
    }
    let mut conn = state.db.acquire().await?;
    match forgust_db::routes::lookup(&mut conn, id).await? {
        Some(h) if h.source_type == "project" => forgust_db::projects::find(&mut *conn, h.source_id).await?.ok_or(ApiError::NotFound),
        _ => Err(ApiError::NotFound),
    }
}

pub async fn load_namespace(state: &AppState, id: &str) -> ApiResult<Namespace> {
    if let Ok(n) = id.parse::<i64>() {
        return forgust_db::namespaces::find(&state.db, n).await?.ok_or(ApiError::NotFound);
    }
    let mut conn = state.db.acquire().await?;
    match forgust_db::routes::lookup(&mut conn, id).await? {
        Some(h) if h.source_type == "namespace" => forgust_db::namespaces::find(&mut *conn, h.source_id).await?.ok_or(ApiError::NotFound),
        _ => Err(ApiError::NotFound),
    }
}

/// Load a project the principal may act on (404 when it cannot see it).
pub async fn project_for(state: &AppState, principal: &Principal, id: &str, action: ProjectAction) -> ApiResult<Project> {
    let p = load_project(state, id).await?;
    require_project(state, principal, action, &p).await?;
    Ok(p)
}

pub async fn group_for(state: &AppState, principal: &Principal, id: &str, action: GroupAction) -> ApiResult<Namespace> {
    let ns = load_namespace(state, id).await?;
    require_group(state, principal, action, &ns).await?;
    Ok(ns)
}

#[derive(Deserialize)]
pub struct Paging {
    #[serde(default = "default_page")]
    pub page: i64,
    #[serde(default = "default_per_page")]
    pub per_page: i64,
    #[serde(default)]
    pub search: String,
}

fn default_page() -> i64 {
    1
}
fn default_per_page() -> i64 {
    20
}

/// `(limit, offset)` of a page: at most 100 a page, pages from 1.
pub fn page_window(page: i64, per_page: i64) -> (i64, i64) {
    let per = per_page.clamp(1, 100);
    (per, (page.max(1) - 1) * per)
}

impl Paging {
    pub fn limit(&self) -> i64 {
        page_window(self.page, self.per_page).0
    }
    pub fn offset(&self) -> i64 {
        page_window(self.page, self.per_page).1
    }
}
