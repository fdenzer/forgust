//! The map model cached by the server and presented to clients.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// The map of a commit: its blocks, the links between them, and who knows each.
#[derive(Serialize, Deserialize, ToSchema, Clone)]
pub struct RepoMap {
    /// The commit mapped.
    pub commit: String,
    /// The branch it is the head of: the default one, or a merge request's source.
    #[serde(rename = "ref")]
    pub git_ref: String,
    pub blocks: Vec<MapBlock>,
    /// From the block that needs to the one needed.
    pub links: Vec<MapLink>,
    /// How many files are in no block (READMEs, a workspace's manifest…), and the first ones.
    pub unassigned: usize,
    pub unassigned_sample: Vec<String>,
    /// What could not be read: a manifest that does not parse, a block assay.toml names but
    /// that is not there…
    pub warnings: Vec<String>,
    /// Why assay.toml could not be read: nothing is mapped until it is fixed.
    pub config_error: Option<String>,
    /// The repository has an assay.toml at its top (corrections go there, else in a new one).
    pub config_file: bool,
    /// The days of history that tell who knows a block.
    pub days: u32,
}

/// A part of the repository built, run or deployed apart.
#[derive(Serialize, Deserialize, ToSchema, Clone)]
pub struct MapBlock {
    /// Stable while its name is: what assay.toml names it by.
    pub id: String,
    pub name: String,
    /// What it is for, in a line: its manifest's (a package's description, an image's
    /// `org.opencontainers.image.description` label), or assay.toml's.
    pub description: Option<String>,
    pub kind: MapKind,
    /// A guess from its manifest (its dependencies, a binary) or its image, which assay.toml
    /// corrects.
    pub role: Option<MapRole>,
    /// The folders or files whose files are its own.
    pub roots: Vec<MapPath>,
    /// The files (or a folder of them) that declare it.
    pub manifests: Vec<MapPath>,
    /// The block it is part of (a database's schema, in its crate).
    pub parent: Option<String>,
    /// The image a service runs.
    pub image: Option<String>,
    pub files: usize,
    /// Code first, then the most files.
    pub languages: Vec<MapLanguage>,
    /// The CI jobs that build or test it.
    pub jobs: Vec<String>,
    /// Its CODEOWNERS owners, then assay.toml's referents: `@user`, `@group` or an address.
    pub owners: Vec<String>,
    /// Who changed it lately, most commits first: people to ask, never a score.
    pub people: Vec<MapPerson>,
    /// Who reviewed its changes in the merge requests merged lately, most reviews first.
    pub reviewers: Vec<MapReviewer>,
    /// How many people made at least a fifth of its recent commits: 1, only one knows it.
    pub bus_factor: Option<usize>,
    /// Declared by assay.toml rather than found.
    pub configured: bool,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MapKind {
    Rust,
    Node,
    Python,
    Go,
    Docker,
    Service,
    Helm,
    Kubernetes,
    Ansible,
    Terraform,
    Pulumi,
    Migrations,
    Ci,
    Docs,
    Other,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MapRole {
    Web,
    Api,
    Cli,
    Library,
    Database,
    Cache,
    Queue,
    Search,
    Storage,
    Mail,
}

/// A path of the repository: `.` is its top.
#[derive(Serialize, Deserialize, ToSchema, Clone)]
pub struct MapPath {
    pub path: String,
    /// A folder, not a file.
    pub dir: bool,
}

#[derive(Serialize, Deserialize, ToSchema, Clone)]
pub struct MapLanguage {
    pub name: String,
    pub files: usize,
    /// `#rrggbb`, as the repository's language bar shows it; none for prose and data (JSON…).
    pub color: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone)]
pub struct MapPerson {
    pub name: String,
    /// Their account, by their verified email.
    pub username: Option<String>,
    /// Their commits there, within the days of history read.
    pub commits: usize,
    /// The day of their latest one (`YYYY-MM-DD`).
    pub last: String,
}

/// Someone who reviewed a block's changes: approved, reviewed or commented a merge request that
/// changed it, not as its author.
#[derive(Serialize, Deserialize, ToSchema, Clone)]
pub struct MapReviewer {
    pub username: String,
    pub name: String,
    /// The merge requests they reviewed there, within the days of history read.
    pub reviews: usize,
    /// The day of the latest (`YYYY-MM-DD`).
    pub last: String,
}

/// `from` needs `to`.
#[derive(Serialize, Deserialize, ToSchema, Clone)]
pub struct MapLink {
    pub from: String,
    pub to: String,
    pub kind: MapLinkKind,
    /// A guess (a service's environment names the other as a host, a chart or a manifest names
    /// an image by its name), not declared.
    pub inferred: bool,
    /// The file that says so.
    pub via: String,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MapLinkKind {
    Uses,
    Builds,
    Runs,
    DependsOn,
    Connects,
    Calls,
}

/// A map as the Smart View shows it, and what tells a path's block as assay does.
pub struct ShownMap {
    pub map: RepoMap,
    /// The files left out of every block (assay's defaults: `vendor/`, `fixtures/`…, then
    /// assay.toml's `exclude`): in none, whatever root holds them.
    pub left_out: forgust_assay::Patterns,
}

impl ShownMap {
    /// The block a file or a folder is in, if any.
    pub fn block_of(&self, path: &str) -> Option<&MapBlock> {
        if self.left_out.matches(path) { None } else { block_of(&self.map, path) }
    }
}

/// The block a path is in: the one whose root holds it the deepest, as assay finds it.
fn block_of<'a>(map: &'a RepoMap, path: &str) -> Option<&'a MapBlock> {
    let holds = |root: &str| root == "." || path == root || path.strip_prefix(root).is_some_and(|rest| rest.starts_with('/'));
    let depth = |root: &str| if root == "." { 0 } else { root.len() };
    let mut best: Option<(&MapBlock, usize)> = None;
    for b in &map.blocks {
        for r in b.roots.iter().filter(|r| holds(&r.path)) {
            if best.is_none_or(|(_, d)| depth(&r.path) > d) {
                best = Some((b, depth(&r.path)));
            }
        }
    }
    best.map(|(b, _)| b)
}
