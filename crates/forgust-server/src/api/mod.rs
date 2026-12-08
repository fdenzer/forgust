//! REST API under `/api/v1` (our own API; `/api/v4` compatibility comes in M4/M5).

pub mod openapi;

pub use forgust_api_accounts::{admin, auth, avatars, groups, projects, user};
pub use forgust_api_ci::{ai_review, analytics, bot, ci, environments, imports, registry, renovate, security, tests};
pub use forgust_api_projects::{
    attention, awards, coverage, issues, milestones, mirrors, mr, notifications, releases, repo, review, search, smart_view,
};
pub use forgust_server_core::resources::{Paging, dto, group_for, load_namespace, load_project, page_window, project_for};

use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;

use crate::auth::Viewer;
use crate::auth::authz::{GroupAction, ProjectAction, require_group, require_project};
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(forgust_api_accounts::router())
        .merge(forgust_api_projects::router())
        .merge(forgust_api_ci::router())
        .route("/oauth/authorize", get(crate::oauth::authorize_info).post(crate::oauth::authorize))
        // misc
        .route("/resolve", get(resolve_path))
        .route("/highlight.css", get(highlight_css))
        .route("/version", get(version))
        .route("/openapi.json", get(openapi::spec))
}

#[derive(Deserialize, utoipa::IntoParams)]
pub struct ResolveQuery {
    /// A URL path: group/project, a group or a username.
    path: String,
}

/// Resolve a URL path to a project, group or user namespace (used by the web app
/// for GitLab-shaped URLs). Old paths report where they moved.
#[utoipa::path(get, path = "/api/v1/resolve", params(ResolveQuery), responses((status = 200, body = dto::Resolved)), tag = "projects")]
async fn resolve_path(State(state): State<AppState>, Viewer(p): Viewer, Query(q): Query<ResolveQuery>) -> ApiResult<Json<dto::Resolved>> {
    let path = q.path.trim_matches('/');
    let mut conn = state.db.acquire().await?;
    let hit = forgust_db::routes::lookup(&mut conn, path).await?.ok_or(ApiError::NotFound)?;
    drop(conn);
    let kind = if hit.source_type == "project" {
        let proj = forgust_db::projects::find(&state.db, hit.source_id).await?.ok_or(ApiError::NotFound)?;
        require_project(&state, &p, ProjectAction::Read, &proj).await?;
        "project"
    } else {
        let ns = forgust_db::namespaces::find(&state.db, hit.source_id).await?.ok_or(ApiError::NotFound)?;
        if ns.is_group() {
            require_group(&state, &p, GroupAction::Read, &ns).await?;
            "group"
        } else {
            // a person's page (their profile) is open to signed-in people, like
            // the user search; what it lists is filtered by what they may see
            if p.direct_user().is_none() {
                return Err(ApiError::Unauthorized);
            }
            let owner = match ns.owner_id {
                Some(id) => forgust_db::users::find(&state.db, id).await?,
                None => None,
            };
            if !owner.is_some_and(|u| u.is_active() && !u.is_bot()) {
                return Err(ApiError::NotFound);
            }
            "user"
        }
    };
    Ok(Json(dto::Resolved { kind: kind.into(), id: hit.source_id, full_path: hit.path, redirected: hit.redirected }))
}

/// The style sheet of syntax highlighting (for the web app).
#[utoipa::path(get, path = "/api/v1/highlight.css", responses((status = 200, content_type = "text/css")), tag = "repository")]
async fn highlight_css(State(state): State<AppState>) -> impl axum::response::IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "text/css"), (axum::http::header::CACHE_CONTROL, "public, max-age=86400")],
        state.highlighter.css().to_string(),
    )
}

#[derive(serde::Serialize, utoipa::ToSchema)]
pub struct ServerVersion {
    pub name: &'static str,
    pub version: &'static str,
}

/// The server's name and version.
#[utoipa::path(get, path = "/api/v1/version", responses(
    (status = 200, body = ServerVersion),
    (status = 401, description = "Not signed in, and the instance hides its release"),
), tag = "auth")]
async fn version(_: crate::auth::VersionShown) -> Json<ServerVersion> {
    Json(ServerVersion { name: "Forgust", version: env!("CARGO_PKG_VERSION") })
}
