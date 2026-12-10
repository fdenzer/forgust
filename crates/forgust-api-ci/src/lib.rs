//! CI, analytics and project integration endpoints.

pub mod ai_review;
pub mod analytics;
pub mod bot;
pub mod ci;
pub mod environments;
pub mod imports;
pub mod registry;
pub mod renovate;
pub mod security;
pub mod tests;

use axum::Router;
use axum::routing::{delete, get, post, put};
use forgust_server_core::resources::{Paging, group_for, page_window, project_for};
use forgust_server_core::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        // imports from GitLab and GitHub
        .route("/imports", get(imports::list).post(imports::create))
        .route("/imports/sources", get(imports::sources))
        .route("/imports/connect", post(imports::connect))
        .route("/imports/projects", post(imports::projects))
        .route("/imports/lookup", post(imports::lookup))
        .route("/imports/{id}", get(imports::show))
        .route("/imports/{id}/start", post(imports::start))
        .route("/imports/{id}/cancel", post(imports::cancel))
        .route("/imports/{id}/retry", post(imports::retry))
        .route("/projects/{id}/security/findings", get(security::findings))
        .route("/projects/{id}/security/findings/{finding_id}", get(security::finding))
        .route("/projects/{id}/security/findings/{finding_id}/dismiss", post(security::dismiss))
        .route("/projects/{id}/security/findings/{finding_id}/reopen", post(security::reopen))
        .route("/projects/{id}/merge_requests/{iid}/security", get(security::merge_request))
        .route("/projects/{id}/security/scanning", get(security::scanning).put(security::set_scanning))
        .route("/projects/{id}/security/scanning/run", post(security::run_scan))
        .route("/groups/{id}/security/scanning", get(security::group_scanning).put(security::set_group_scanning))
        .route("/admin/security/scanning", get(security::admin_scanning).put(security::set_admin_scanning))
        .route("/projects/{id}/renovate", get(renovate::get).put(renovate::set))
        .route("/projects/{id}/renovate/run", post(renovate::run_now))
        .route("/projects/{id}/renovate/host_rules", get(renovate::host_rules).post(renovate::add_host_rule))
        .route("/projects/{id}/renovate/host_rules/{rule_id}", delete(renovate::delete_host_rule))
        .route("/groups/{id}/renovate", get(renovate::group_get).put(renovate::group_set))
        .route("/admin/renovate", get(renovate::admin_get).put(renovate::admin_set))
        .route("/projects/{id}/bot", get(bot::get).put(bot::set))
        .route("/projects/{id}/bot/commands", get(bot::commands))
        .route("/groups/{id}/bot", get(bot::group_get).put(bot::group_set))
        .route("/projects/{id}/ai_review", get(ai_review::get).put(ai_review::set))
        .route("/projects/{id}/merge_requests/{iid}/ai_review", get(ai_review::mr_status).post(ai_review::mr_request))
        .route("/admin/ai_review", get(ai_review::admin_get).put(ai_review::admin_set))
        .route("/admin/ai_review/models", post(ai_review::admin_models))
        .route("/admin/renovate/host_rules", get(renovate::admin_host_rules).post(renovate::admin_add_host_rule))
        .route("/admin/renovate/host_rules/{rule_id}", delete(renovate::admin_delete_host_rule))
        .route("/projects/{id}/registry", get(registry::info))
        .route("/projects/{id}/environments", get(environments::list))
        .route("/projects/{id}/environments/{env_id}", get(environments::show).delete(environments::delete))
        .route("/projects/{id}/environments/{env_id}/stop", post(environments::stop))
        .route("/projects/{id}/protected_environments", get(environments::protected).post(environments::protect))
        .route("/projects/{id}/protected_environments/{pe_id}", delete(environments::unprotect))
        .route("/projects/{id}/registry/repositories/{repository_id}", delete(registry::delete_repository))
        .route("/projects/{id}/registry/repositories/{repository_id}/tags", get(registry::tags))
        .route("/projects/{id}/registry/repositories/{repository_id}/tags/{tag}", delete(registry::delete_tag))
        .route("/projects/{id}/registry/cleanup_policy", get(registry::cleanup_policy).put(registry::set_cleanup_policy))
        .route("/projects/{id}/registry/cleanup", post(registry::run_cleanup))
        .route("/projects/{id}/pipelines/{iid}/test_report", get(tests::pipeline_tests))
        .route("/projects/{id}/pipelines/{iid}/test_cases", get(tests::pipeline_test_cases))
        .route("/projects/{id}/merge_requests/{iid}/test_summary", get(tests::mr_tests))
        .route("/projects/{id}/analytics/health", get(analytics::project_health))
        .route("/projects/{id}/analytics/ci", get(analytics::project_ci))
        .route("/projects/{id}/analytics/coverage", get(analytics::project_coverage))
        .route("/projects/{id}/analytics/contributors", get(analytics::project_contributors))
        .route("/projects/{id}/analytics/metrics", get(analytics::metrics_export).put(analytics::set_metrics_export))
        .route("/groups/{id}/analytics/health", get(analytics::group_health))
        .route("/groups/{id}/analytics/ci", get(analytics::group_ci))
        .route("/groups/{id}/analytics/contributors", get(analytics::group_contributors))
        .route("/groups/{id}/analytics/projects", get(analytics::group_project_summaries))
        // CI/CD (M4)
        .route("/admin/runners", get(ci::instance_runners).post(ci::create_instance_runner))
        .route("/groups/{id}/runners", get(ci::group_runners).post(ci::create_group_runner))
        .route("/projects/{id}/runners", get(ci::project_runners).post(ci::create_project_runner))
        .route("/runners/{id}", get(ci::show_runner).put(ci::update_runner).delete(ci::delete_runner))
        .route("/runners/{id}/reset_token", post(ci::reset_runner_token))
        .route("/runners/{id}/jobs", get(ci::runner_jobs))

        .route("/projects/{id}/pipelines", get(ci::list_pipelines).post(ci::run_pipeline))
        .route("/projects/{id}/pipelines/{iid}", get(ci::show_pipeline))
        .route("/projects/{id}/pipelines/{iid}/cancel", post(ci::cancel_pipeline))
        .route("/projects/{id}/pipelines/{iid}/retry", post(ci::retry_pipeline))
        .route("/projects/{id}/commit_statuses", get(ci::commit_statuses))
        .route("/projects/{id}/merge_requests/{iid}/pipelines", get(ci::mr_pipelines))
        .route("/projects/{id}/jobs/{job_id}", get(ci::show_job))
        .route("/projects/{id}/jobs/{job_id}/trace", get(ci::job_trace))
        .route("/projects/{id}/jobs/{job_id}/raw", get(ci::job_raw))
        .route("/projects/{id}/jobs/{job_id}/cancel", post(ci::cancel_job))
        .route("/projects/{id}/jobs/{job_id}/retry", post(ci::retry_job))
        .route("/projects/{id}/jobs/{job_id}/play", post(ci::play_job))
        .route("/projects/{id}/jobs/{job_id}/unschedule", post(ci::unschedule_job))
        .route("/projects/{id}/jobs/{job_id}/artifacts", get(ci::job_artifacts))
        .route("/projects/{id}/jobs/{job_id}/artifacts/tree", get(ci::artifact_tree))
        .route("/projects/{id}/jobs/{job_id}/artifacts/file", get(ci::artifact_file))
        .route("/projects/{id}/ci/settings", get(ci::ci_settings).put(ci::update_ci_settings))
        .route("/projects/{id}/variables", get(ci::project_variables).post(ci::set_project_variable))
        .route("/projects/{id}/variables/{key}", delete(ci::delete_project_variable))
        .route("/groups/{id}/variables", get(ci::group_variables).post(ci::set_group_variable))
        .route("/groups/{id}/variables/{key}", delete(ci::delete_group_variable))
        .route("/projects/{id}/job_token_allowlist", get(ci::job_token_allowlist).post(ci::allow_job_token))
        .route("/projects/{id}/job_token_allowlist/{source_id}", delete(ci::disallow_job_token))
        .route("/projects/{id}/pipeline_schedules", get(ci::list_schedules).post(ci::create_schedule))
        .route("/projects/{id}/pipeline_schedules/{sid}", put(ci::update_schedule).delete(ci::delete_schedule))
        .route("/projects/{id}/pipeline_schedules/{sid}/play", post(ci::play_schedule))
}
