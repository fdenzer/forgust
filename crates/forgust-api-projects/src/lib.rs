//! Repository, review and collaboration endpoints.

pub mod attention;
pub mod awards;
pub mod coverage;
pub mod issues;
pub mod milestones;
pub mod mirrors;
pub mod mr;
pub mod notifications;
pub mod releases;
pub mod repo;
pub mod review;
pub mod search;
pub mod smart_view;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{delete, get, post, put};
use forgust_server_core::resources::{Paging, group_for, page_window, project_for};
use forgust_server_core::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/user/gpg_keys", get(review::list_gpg_keys).post(review::add_gpg_key))
        .route("/user/gpg_keys/{id}", delete(review::delete_gpg_key))
        .route("/projects/{id}/attention", get(attention::attention))
        .route("/projects/{id}/mirrors", get(mirrors::list).post(mirrors::create))
        .route("/projects/{id}/mirrors/{mirror_id}", put(mirrors::update).delete(mirrors::delete))
        .route("/projects/{id}/mirrors/{mirror_id}/update", post(mirrors::update_now))
        // repository (M2)
        .route("/projects/{id}/repository/resolve", get(repo::resolve))
        .route("/projects/{id}/repository/tree", get(repo::tree))
        .route("/projects/{id}/repository/blob", get(repo::blob))
        .route("/projects/{id}/repository/raw", get(repo::raw))
        .route("/projects/{id}/repository/readme", get(repo::readme))
        .route("/projects/{id}/repository/last_commits", get(repo::last_commits))
        .route("/projects/{id}/repository/stats", get(repo::stats))
        .route("/projects/{id}/repository/archive", get(repo::archive))
        .route("/projects/{id}/repository/commits", get(repo::commits).post(repo::create_commit))
        .route("/projects/{id}/repository/commits/{sha}", get(repo::commit))
        .route("/projects/{id}/repository/commits/{sha}/signature", get(review::commit_signature))
        .route("/projects/{id}/repository/signatures", post(review::signatures))
        .route("/projects/{id}/push_rule", get(review::push_rule).put(review::set_push_rule))
        .route("/projects/{id}/lfs_locks", get(review::lfs_locks))
        .route("/projects/{id}/smart_view", get(smart_view::get).put(smart_view::set))
        .route("/admin/smart_view", get(smart_view::admin_get).put(smart_view::admin_set))
        .route("/projects/{id}/lfs_locks/{lock_id}", delete(review::unlock))
        .route("/projects/{id}/repository/commits/{sha}/diff", get(repo::commit_diff))
        .route("/projects/{id}/repository/compare", get(repo::compare))
        .route("/projects/{id}/repository/branches", get(repo::branches).post(repo::create_branch))
        .route("/projects/{id}/repository/branches/{*branch}", delete(repo::delete_branch))
        .route("/projects/{id}/repository/tags", get(repo::tags).post(repo::create_tag))
        .route("/projects/{id}/merge_requests/{iid}/reactions", get(awards::mr_reactions).post(awards::mr_react))
        .route("/projects/{id}/issues/{iid}/reactions", get(awards::issue_reactions).post(awards::issue_react))
        .route("/user/notification_settings", get(notifications::mine).put(notifications::set_mine))
        .route("/user/notification_channels", get(notifications::channels).put(notifications::set_channel))
        .route("/user/notifications", get(notifications::inbox))
        .route("/user/notifications/read", post(notifications::read_all))
        .route("/user/notifications/{id}/read", post(notifications::read_one))
        .route("/unsubscribe/{user_id}/{project_id}/{sig}", get(notifications::unsubscribe_info).post(notifications::unsubscribe))
        .route("/projects/{id}/notification_settings", get(notifications::project).put(notifications::set_project))
        .route("/search", get(search::search))
        .route("/search/code", get(search::code))
        .route("/search/code/languages", get(search::code_languages))
        .route("/projects/{id}/merge_requests/{iid}/coverage", get(coverage::mr_line_coverage))
        .route("/projects/{id}/merge_requests/{iid}/coverage_change", get(coverage::mr_coverage_change))
        .route("/projects/{id}/milestones", get(milestones::list).post(milestones::create))
        .route("/projects/{id}/milestones/{milestone_id}", get(milestones::show).put(milestones::update).delete(milestones::delete))
        .route("/projects/{id}/releases", get(releases::list).post(releases::create))
        .route("/projects/{id}/releases/{tag}", get(releases::show).put(releases::update).delete(releases::delete))
        .route("/projects/{id}/releases/{tag}/links", post(releases::add_link))
        .route("/projects/{id}/releases/{tag}/links/{link_id}", delete(releases::delete_link))
        // streamed and capped by limits.max_upload_bytes
        .route("/projects/{id}/uploads", post(releases::upload).layer(DefaultBodyLimit::disable()))
        .route("/projects/{id}/repository/tags/{*tag}", delete(repo::delete_tag))
        .route("/projects/{id}/repository/blame", get(repo::blame))
        .route("/projects/{id}/repository/files", get(repo::files))
        .route("/projects/{id}/repository/map", get(smart_view::map))
        .route("/projects/{id}/repository/map/block", get(smart_view::path_block))
        .route("/projects/{id}/repository/map/history", get(smart_view::history))
        .route("/projects/{id}/markdown", post(repo::markdown))
        .route("/projects/{id}/templates/{kind}", get(repo::templates))
        // merge requests (M3)
        .route("/projects/{id}/merge_requests", get(mr::list).post(mr::create))
        .route("/projects/{id}/merge_requests_count", get(mr::count))
        // issues and labels
        .route("/projects/{id}/issues", get(issues::list).post(issues::create))
        .route("/projects/{id}/issues/{iid}", get(issues::show).put(issues::update))
        .route("/projects/{id}/issues/{iid}/notes", get(issues::notes).post(issues::create_note))
        .route("/projects/{id}/issues/{iid}/notes/{note_id}", put(issues::edit_note).delete(issues::delete_note))
        .route("/projects/{id}/labels", get(issues::labels).post(issues::create_label))
        .route("/projects/{id}/labels/{label_id}", put(issues::update_label).delete(issues::delete_label))
        .route("/projects/{id}/merge_requests/{iid}", get(mr::show).put(mr::update))
        .route("/projects/{id}/merge_requests/{iid}/close", post(mr::close))
        .route("/projects/{id}/merge_requests/{iid}/labels", put(mr::set_labels))
        .route("/projects/{id}/merge_requests/{iid}/reopen", post(mr::reopen))
        .route("/projects/{id}/merge_requests/{iid}/merge_status", get(mr::merge_status))
        .route("/projects/{id}/merge_requests/{iid}/code_owners", get(review::code_owners))
        .route("/projects/{id}/merge_requests/{iid}/blocks", get(smart_view::mr_blocks))
        .route("/projects/{id}/merge_requests/{iid}/merge_train", post(mr::add_to_train).delete(mr::remove_from_train))
        .route("/projects/{id}/merge_trains", get(mr::merge_trains))
        .route("/projects/{id}/merge_requests/{iid}/merge", post(mr::merge))
        .route("/projects/{id}/merge_requests/{iid}/auto_merge", post(mr::auto_merge).delete(mr::cancel_auto_merge))
        .route("/projects/{id}/merge_requests/{iid}/rebase", post(mr::rebase))
        .route("/projects/{id}/merge_requests/{iid}/approve", post(mr::approve))
        .route("/projects/{id}/merge_requests/{iid}/unapprove", post(mr::unapprove))
        .route("/projects/{id}/merge_requests/{iid}/request_changes", post(mr::request_changes))
        .route("/projects/{id}/merge_requests/{iid}/stack", put(mr::stack_on).delete(mr::leave_stack))
        .route("/projects/{id}/merge_requests/{iid}/stack/rebase", post(mr::rebase_stack))
        .route("/projects/{id}/merge_requests/{iid}/reviewers/{user_id}/rerequest", post(mr::rerequest_review))
        .route("/projects/{id}/merge_requests/{iid}/commits", get(mr::commits))
        .route("/projects/{id}/merge_requests/{iid}/diff", get(mr::diff))
        .route("/projects/{id}/merge_requests/{iid}/notes", get(mr::notes).post(mr::create_note))
        .route("/projects/{id}/merge_requests/{iid}/notes/{note_id}", put(mr::edit_note).delete(mr::delete_note))
        .route("/projects/{id}/merge_requests/{iid}/notes/{note_id}/resolve", post(mr::resolve_note))
        .route("/projects/{id}/merge_requests/{iid}/notes/{note_id}/apply_suggestion", post(mr::apply_suggestion))
        .route("/projects/{id}/approval_rules", get(mr::rules).post(mr::upsert_rule))
        .route("/projects/{id}/approval_rules/{rule_id}", delete(mr::delete_rule))
        .route("/{kind}/{id}/hooks", get(mr::list_hooks).post(mr::create_hook))
        .route("/{kind}/{id}/hooks/{hook_id}", delete(mr::delete_hook))
        .route("/{kind}/{id}/hooks/{hook_id}/deliveries", get(mr::hook_deliveries))
        .route("/events", get(mr::events))
}
