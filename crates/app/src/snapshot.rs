//! Immutable view of a repository at one point in time, built off the UI thread.

use std::collections::HashMap;
use std::sync::Arc;

use git_core::{Commit, GitBackend, Head, Log, Reference, Stash, WorkingTree};
use git_graph::{GraphCommit, Id, Layout, Wip};

/// Maximum number of commits loaded per repository.
pub const LOG_LIMIT: usize = 100_000;

/// Input of the lane layout, kept to recompute it when the WIP row appears
/// or disappears without reloading the history.
#[derive(Debug)]
struct GraphInput {
    commits: Vec<GraphCommit>,
    order: Vec<Id>,
    head: Option<Id>,
    /// Stash rows; their edges to the base commit are dashed.
    dashed: Vec<Id>,
}

/// History parts are shared between snapshots, so a status-only refresh
/// does not copy the commits.
#[derive(Debug, Clone)]
pub struct RepoSnapshot {
    /// Commits in display order (topological, newest first).
    pub commits: Arc<Vec<Commit>>,
    /// Commit id → index into `commits`.
    pub index: Arc<HashMap<String, usize>>,
    graph: Arc<GraphInput>,
    /// Graph rows; row 0 is the WIP row if `has_wip`.
    pub layout: Arc<Layout>,
    /// Ids of the rows in `commits` that are stashes.
    pub stash_ids: Arc<std::collections::HashSet<String>>,
    /// The working tree has changes; a WIP row is shown above the commits.
    pub has_wip: bool,
    pub refs: Vec<Reference>,
    /// Commit index → indices into `refs` pointing at it.
    pub refs_by_commit: HashMap<usize, Vec<usize>>,
    pub stashes: Vec<Stash>,
    pub working_tree: WorkingTree,
    pub head: Head,
    /// More commits exist than [`LOG_LIMIT`].
    pub truncated: bool,
    /// Operation in progress (merge, rebase, cherry-pick, revert).
    pub state: git_core::RepoState,
    /// Names of the configured remotes.
    pub remotes: Vec<String>,
    /// Fetch URL per remote (name, URL).
    pub remote_urls: Vec<(String, String)>,
    /// Remotes defined outside the repository config (e.g. global), which
    /// cannot be removed, renamed or edited here (M6-18).
    pub external_remotes: Vec<(String, git_core::ConfigScope)>,
    /// Git flow configuration, if initialized (M7-06).
    pub flow: Option<git_core::FlowConfig>,
    /// What `user.name` / `user.email` resolve to, with their origin (M8-02).
    pub identity: git_core::ResolvedIdentity,
    /// `core.sshCommand` with its origin (M8-05).
    pub ssh: git_core::SshConfig,
    /// A Git flow finish that has not completed yet (M7-10).
    pub flow_finish: Option<git_core::flow_finish::FinishPlan>,
    /// Prepared message (`MERGE_MSG`) of an operation a commit concludes.
    pub merge_message: Option<String>,
    /// Configured `commit.template` content.
    pub commit_template: Option<String>,
    /// Apply / remove comments / comment character (M10-06).
    pub template_options: git_core::commit_template::TemplateOptions,
    /// External editor of the repository (M10-11); `None`: global setting.
    pub repo_editor: Option<String>,
    /// The whole history when this snapshot shows only the commits of
    /// visible branches (hidden or soloed branches, M5-08).
    pub unfiltered: Option<Arc<RepoSnapshot>>,
    /// Filter this snapshot was built with.
    pub applied_filter: crate::ref_filter::RefFilter,
    /// The Git flow layout is on (M13-02): lanes grouped by branch type.
    pub flow_layout: bool,
    /// The Git flow layout avoids crossing lines (finding #66); stored per
    /// repository, on by default, used only while `flow_layout` is on.
    pub flow_avoid_crossings: bool,
    /// Lane groups and colors of the Git flow layout, kept for re-layouts
    /// (WIP row appears or disappears).
    flow_hints: Option<Arc<Vec<Option<git_graph::LaneHint>>>>,
    /// Branch types of the Git flow layout, for labels and tooltips (M13-04).
    flow_types: Option<Arc<git_graph::flow::Classification>>,
}

/// The remotes part of a snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct Remotes {
    pub names: Vec<String>,
    pub urls: Vec<(String, String)>,
    pub external: Vec<(String, git_core::ConfigScope)>,
    /// Git flow configuration (also only in the config).
    pub flow: Option<git_core::FlowConfig>,
    /// Git identity (only in the config, M8-02).
    pub identity: git_core::ResolvedIdentity,
    /// SSH key setting (only in the config, M8-05).
    pub ssh: git_core::SshConfig,
}

impl Remotes {
    /// Reads the remotes from the backend. Blocking.
    pub fn load(backend: &dyn GitBackend) -> Result<Self, String> {
        let names = backend.remotes().map_err(|e| e.to_string())?;
        let mut urls = Vec::new();
        for remote in &names {
            if let Some(url) = backend.remote_url(remote).map_err(|e| e.to_string())? {
                urls.push((remote.clone(), url));
            }
        }
        let external = backend.external_remotes().map_err(|e| e.to_string())?;
        let flow = backend.flow_config().map_err(|e| e.to_string())?;
        let identity = backend.identity().map_err(|e| e.to_string())?;
        let ssh = backend.ssh_config().map_err(|e| e.to_string())?;
        Ok(Self {
            names,
            urls,
            external,
            flow,
            identity,
            ssh,
        })
    }

    /// The remotes `snapshot` shows.
    pub fn of(snapshot: &RepoSnapshot) -> Self {
        Self {
            names: snapshot.remotes.clone(),
            urls: snapshot.remote_urls.clone(),
            external: snapshot.external_remotes.clone(),
            flow: snapshot.flow.clone(),
            identity: snapshot.identity.clone(),
            ssh: snapshot.ssh.clone(),
        }
    }
}

impl RepoSnapshot {
    /// Where remote `name` is defined if not in the repository config.
    pub fn external_remote(&self, name: &str) -> Option<git_core::ConfigScope> {
        self.external_remotes
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, scope)| *scope)
    }

    /// Reads everything from the backend. Blocking; call via `spawn_blocking`.
    pub fn load(backend: &dyn GitBackend) -> Result<Self, String> {
        let log = backend.log(LOG_LIMIT).map_err(|e| e.to_string())?;
        let head = backend.head().map_err(|e| e.to_string())?;
        let refs = backend.references().map_err(|e| e.to_string())?;
        let stashes = backend.stashes().map_err(|e| e.to_string())?;
        let working_tree = backend.working_tree().map_err(|e| e.to_string())?;
        let mut snapshot = Self::build(log, head, refs, stashes, working_tree)?;
        snapshot.state = backend.state().map_err(|e| e.to_string())?;
        let remotes = Remotes::load(backend)?;
        snapshot.remotes = remotes.names;
        snapshot.remote_urls = remotes.urls;
        snapshot.external_remotes = remotes.external;
        snapshot.flow = remotes.flow;
        snapshot.identity = remotes.identity;
        snapshot.ssh = remotes.ssh;
        snapshot.flow_finish = backend.flow_finish().map_err(|e| e.to_string())?;
        snapshot.merge_message = backend.merge_message().map_err(|e| e.to_string())?;
        snapshot.commit_template = backend.commit_template().map_err(|e| e.to_string())?;
        snapshot.template_options = backend
            .commit_template_options()
            .map_err(|e| e.to_string())?;
        snapshot.repo_editor = backend.external_editor().map_err(|e| e.to_string())?;
        // The Git flow layout stored per repository (M13-03).
        snapshot.flow_avoid_crossings =
            backend.flow_avoid_crossings().map_err(|e| e.to_string())?;
        if backend.flow_layout().map_err(|e| e.to_string())? {
            snapshot = snapshot.with_flow_layout(true)?;
        }
        Ok(snapshot)
    }

    /// Orders the commits, computes the graph layout and the lookup tables.
    pub fn build(
        mut log: Log,
        head: Head,
        refs: Vec<Reference>,
        stashes: Vec<Stash>,
        working_tree: WorkingTree,
    ) -> Result<Self, String> {
        // Stashes become graph rows attached to their base commit.
        let first_stash = log.commits.len();
        for stash in &stashes {
            log.commits.push(Commit {
                id: stash.id.clone(),
                parents: stash.base.iter().cloned().collect(),
                summary: git_core::stash_label(&stash.message),
                body: String::new(),
                author: stash.author.clone(),
                email: String::new(),
                author_time: stash.time,
                commit_time: stash.time,
                committer: String::new(),
            });
        }
        let stash_ids: std::collections::HashSet<String> =
            stashes.iter().map(|s| s.id.clone()).collect();
        let dashed: Vec<Id> = (first_stash..log.commits.len())
            .map(|i| Id(i as u32))
            .collect();
        let count = log.commits.len();
        let position: HashMap<&str, u32> = log
            .commits
            .iter()
            .enumerate()
            .map(|(i, c)| (c.id.as_str(), i as u32))
            .collect();

        // Parents outside the loaded set get distinct ids after the commits.
        let mut missing: HashMap<String, u32> = HashMap::new();
        let mut id_of = |oid: &str| -> Id {
            match position.get(oid) {
                Some(&i) => Id(i),
                None => {
                    let next = (count + missing.len()) as u32;
                    Id(*missing.entry(oid.to_owned()).or_insert(next))
                }
            }
        };
        // A stash whose base commit is not in the complete history (e.g.
        // after the commit was edited, finding #58) gets no edge: it would
        // run to the bottom of the list. A cut-off history keeps the edge.
        let complete = !log.truncated;
        let graph: Vec<GraphCommit> = log
            .commits
            .iter()
            .enumerate()
            .map(|(i, c)| GraphCommit {
                id: Id(i as u32),
                parents: c
                    .parents
                    .iter()
                    .filter(|p| {
                        !(complete && i >= first_stash && !position.contains_key(p.as_str()))
                    })
                    .map(|p| id_of(p))
                    .collect(),
                time: c.commit_time,
            })
            .collect();
        let head_id = head.target().map(&mut id_of);

        let order = git_graph::topo_order(&graph)
            .map_err(|e| e.to_string())?
            .order;
        let has_wip = !working_tree.is_empty();
        let wip = has_wip.then_some(Wip { head: head_id });
        let options = git_graph::LayoutOptions {
            wip,
            dashed: &dashed,
            hints: None,
            avoid_crossings: false,
        };
        let layout = git_graph::layout_with(&graph, &order, &options).map_err(|e| e.to_string())?;

        let mut slots: Vec<Option<Commit>> = log.commits.into_iter().map(Some).collect();
        let commits: Vec<Commit> = order
            .iter()
            .filter_map(|id| slots.get_mut(id.index()).and_then(Option::take))
            .collect();
        let index: HashMap<String, usize> = commits
            .iter()
            .enumerate()
            .map(|(i, c)| (c.id.clone(), i))
            .collect();

        let mut refs_by_commit: HashMap<usize, Vec<usize>> = HashMap::new();
        for (r, reference) in refs.iter().enumerate() {
            if let Some(&commit) = index.get(&reference.target) {
                refs_by_commit.entry(commit).or_default().push(r);
            }
        }

        Ok(Self {
            commits: Arc::new(commits),
            index: Arc::new(index),
            graph: Arc::new(GraphInput {
                commits: graph,
                order,
                head: head_id,
                dashed,
            }),
            stash_ids: Arc::new(stash_ids),
            layout: Arc::new(layout),
            has_wip,
            refs,
            refs_by_commit,
            stashes,
            working_tree,
            head,
            truncated: log.truncated,
            state: git_core::RepoState::Clean,
            remotes: Vec::new(),
            remote_urls: Vec::new(),
            external_remotes: Vec::new(),
            flow: None,
            identity: git_core::ResolvedIdentity::default(),
            ssh: git_core::SshConfig::default(),
            flow_finish: None,
            merge_message: None,
            commit_template: None,
            template_options: Default::default(),
            repo_editor: None,
            unfiltered: None,
            applied_filter: Default::default(),
            flow_layout: false,
            flow_avoid_crossings: true,
            flow_hints: None,
            flow_types: None,
        })
    }

    /// The same history laid out in the Git flow layout (`on`, M13-02) or
    /// the default one. Without Git flow configuration the default layout
    /// stays. No history is reloaded.
    pub fn with_flow_layout(&self, on: bool) -> Result<Self, String> {
        let types = if on {
            self.flow_classification().map(Arc::new)
        } else {
            None
        };
        let hints = types.as_ref().map(|c| Arc::new(c.lane_hints()));
        let layout = Arc::new(self.compute_layout(self.has_wip, hints.as_deref())?);
        Ok(Self {
            layout,
            flow_layout: hints.is_some(),
            flow_hints: hints,
            flow_types: types,
            ..self.clone()
        })
    }

    /// The same history with "Avoid crossing lines" of the Git flow layout
    /// set to `on` (finding #66); the layout is recomputed only while the
    /// Git flow layout is on. No history is reloaded.
    pub fn with_flow_avoid_crossings(&self, on: bool) -> Result<Self, String> {
        let mut next = Self {
            flow_avoid_crossings: on,
            ..self.clone()
        };
        if self.flow_layout && on != self.flow_avoid_crossings {
            next.layout = Arc::new(next.compute_layout(next.has_wip, next.flow_hints.as_deref())?);
        }
        Ok(next)
    }

    /// Git flow segment of the commit at `index` while the layout is on.
    pub fn flow_segment(&self, index: usize) -> Option<&git_graph::flow::FlowSegment> {
        let types = self.flow_types.as_ref()?;
        let id = *self.graph.order.get(index)?;
        types.segment_of(id)
    }

    /// Faded label at the tip of a deleted branch (M13-04): its name, or
    /// its type when no name is known; none for live branches and unknown
    /// commits.
    pub fn flow_label(&self, index: usize) -> Option<String> {
        use git_graph::flow::{FlowKind, FlowSource};
        let segment = self.flow_segment(index)?;
        let id = *self.graph.order.get(index)?;
        if segment.tip != id
            || segment.source == FlowSource::LiveRef
            || segment.kind == FlowKind::Unknown
            || self.is_stash(&self.commits.get(index)?.id)
        {
            return None;
        }
        Some(
            segment
                .name
                .clone()
                .unwrap_or_else(|| segment.kind.label().to_owned()),
        )
    }

    /// Tooltip of a node or faded label in the Git flow layout (M13-04).
    pub fn flow_tooltip(&self, index: usize) -> Option<String> {
        self.flow_segment(index).map(flow_tooltip)
    }

    fn compute_layout(
        &self,
        has_wip: bool,
        hints: Option<&Vec<Option<git_graph::LaneHint>>>,
    ) -> Result<Layout, String> {
        let options = git_graph::LayoutOptions {
            wip: has_wip.then_some(Wip {
                head: self.graph.head,
            }),
            dashed: &self.graph.dashed,
            hints: hints.map(|h| git_graph::LaneHints { commits: h }),
            avoid_crossings: hints.is_some() && self.flow_avoid_crossings,
        };
        git_graph::layout_with(&self.graph.commits, &self.graph.order, &options)
            .map_err(|e| e.to_string())
    }

    /// Git flow type of every loaded commit (M13-01), indexed by graph id;
    /// `None` without Git flow configuration. Stash rows take the segment
    /// of their base commit.
    pub fn flow_classification(&self) -> Option<git_graph::flow::Classification> {
        use git_graph::flow::{classify, FlowInput, FlowNames, FlowTip};
        let config = self.flow.as_ref()?;
        let graph = &self.graph;
        // Merge subjects by graph id (`order[row]` is the id of `commits[row]`).
        let mut subjects: Vec<Option<String>> = vec![None; graph.commits.len()];
        for (commit, id) in self.commits.iter().zip(&graph.order) {
            if commit.parents.len() > 1 {
                if let Some(slot) = subjects.get_mut(id.index()) {
                    *slot = Some(commit.summary.clone());
                }
            }
        }
        let tips: Vec<FlowTip> = self
            .refs
            .iter()
            .filter(|r| r.kind != git_core::RefKind::Tag)
            .filter_map(|r| {
                let row = *self.index.get(&r.target)?;
                Some(FlowTip {
                    name: r.local_name().to_owned(),
                    commit: graph.order[row],
                    remote: r.kind == git_core::RefKind::RemoteBranch,
                })
            })
            .collect();
        // Stashes are not part of the history: classify without them.
        let stash: std::collections::HashSet<git_graph::Id> =
            graph.dashed.iter().copied().collect();
        let commits: Vec<GraphCommit> = graph
            .commits
            .iter()
            .map(|c| GraphCommit {
                id: c.id,
                parents: if stash.contains(&c.id) {
                    Vec::new()
                } else {
                    c.parents.clone()
                },
                time: c.time,
            })
            .collect();
        let mut result = classify(&FlowInput {
            commits: &commits,
            subjects: &subjects,
            tips: &tips,
            names: FlowNames {
                production: &config.production,
                development: &config.development,
                feature: &config.feature,
                release: &config.release,
                hotfix: &config.hotfix,
            },
        })
        .ok()?;
        for id in &graph.dashed {
            let base = graph.commits[id.index()]
                .parents
                .first()
                .and_then(|p| result.commit_segment.get(p.index()).copied());
            if let (Some(base), Some(slot)) = (base, result.commit_segment.get_mut(id.index())) {
                *slot = base;
            }
        }
        Some(result)
    }

    /// The history restricted to commits reachable from the branches
    /// `filter` shows and HEAD; tags and stashes stay when their commit
    /// does. Without an active filter: the whole history. Keeps this
    /// snapshot's working tree.
    pub fn with_filter(&self, filter: &crate::ref_filter::RefFilter) -> Result<Self, String> {
        // The unfiltered history may still carry an older working tree.
        let base = self
            .unfiltered
            .as_deref()
            .unwrap_or(self)
            .with_working_tree(self.working_tree.clone())?;
        if !filter.is_active() {
            let whole = Self {
                unfiltered: None,
                applied_filter: Default::default(),
                ..base
            };
            let whole = whole.with_flow_avoid_crossings(self.flow_avoid_crossings)?;
            if whole.flow_layout != self.flow_layout {
                return whole.with_flow_layout(self.flow_layout);
            }
            return Ok(whole);
        }
        // Graph ids are positions in the loaded log; `order[row]` is the id
        // of `commits[row]`.
        let graph = &base.graph;
        let id_of = |commit: &str| base.index.get(commit).map(|&row| graph.order[row]);
        let mut tips: Vec<git_graph::Id> = base
            .refs
            .iter()
            .filter(|r| filter.shows(r))
            .filter_map(|r| id_of(&r.target))
            .collect();
        tips.extend(graph.head);
        let mut visible = git_graph::visible_commits(&graph.commits, &tips);
        // Stash rows hang below their base commit.
        for stash in &graph.dashed {
            let base_visible = graph.commits[stash.index()]
                .parents
                .first()
                .is_some_and(|p| visible.get(p.index()) == Some(&true));
            visible[stash.index()] = base_visible;
        }
        let commits: Vec<Commit> = base
            .commits
            .iter()
            .zip(&graph.order)
            .filter(|(c, id)| visible[id.index()] && !base.is_stash(&c.id))
            .map(|(c, _)| c.clone())
            .collect();
        let stashes: Vec<Stash> = base
            .stashes
            .iter()
            .filter(|s| {
                base.index
                    .get(&s.id)
                    .is_some_and(|&row| visible[graph.order[row].index()])
            })
            .cloned()
            .collect();
        let mut filtered = Self::build(
            Log {
                commits,
                truncated: base.truncated,
            },
            base.head.clone(),
            base.refs.clone(),
            stashes,
            base.working_tree.clone(),
        )?;
        filtered.state = base.state.clone();
        filtered.remotes = base.remotes.clone();
        filtered.remote_urls = base.remote_urls.clone();
        filtered.external_remotes = base.external_remotes.clone();
        filtered.flow = base.flow.clone();
        filtered.identity = base.identity.clone();
        filtered.ssh = base.ssh.clone();
        filtered.flow_finish = base.flow_finish.clone();
        filtered.merge_message = base.merge_message.clone();
        filtered.commit_template = base.commit_template.clone();
        filtered.template_options = base.template_options.clone();
        filtered.repo_editor = base.repo_editor.clone();
        filtered.unfiltered = Some(Arc::new(base));
        filtered.applied_filter = filter.clone();
        filtered.flow_avoid_crossings = self.flow_avoid_crossings;
        // Hidden branches are left out before classifying (M13).
        if self.flow_layout {
            filtered = filtered.with_flow_layout(true)?;
        }
        Ok(filtered)
    }

    /// Same history with a new working tree status; the layout is only
    /// recomputed when the WIP row appears or disappears.
    pub fn with_working_tree(&self, working_tree: WorkingTree) -> Result<Self, String> {
        let has_wip = !working_tree.is_empty();
        let layout = if has_wip == self.has_wip {
            Arc::clone(&self.layout)
        } else {
            Arc::new(self.compute_layout(has_wip, self.flow_hints.as_deref())?)
        };
        Ok(Self {
            layout,
            has_wip,
            working_tree,
            ..self.clone()
        })
    }

    pub fn is_stash(&self, id: &str) -> bool {
        self.stash_ids.contains(id)
    }

    /// Number of real commits (stash rows not counted).
    pub fn commit_count(&self) -> usize {
        self.commits.len() - self.stash_ids.len()
    }

    /// Layout row of the commit at `index`.
    pub fn row_of(&self, index: usize) -> usize {
        index + usize::from(self.has_wip)
    }

    /// Checked-out branch name, or `HEAD (abc1234)` when detached.
    pub fn branch_label(&self) -> String {
        match &self.head {
            Head::Branch { name, .. } | Head::Unborn { name } => name.clone(),
            Head::Detached { target } => format!("HEAD ({})", &target[..target.len().min(7)]),
        }
    }

    /// The checked-out local branch and its upstream as `(remote, branch)`.
    pub fn head_upstream(&self) -> Option<(&str, Option<(String, String)>)> {
        let Head::Branch { name, .. } = &self.head else {
            return None;
        };
        let local = self
            .refs
            .iter()
            .find(|r| r.kind == git_core::RefKind::LocalBranch && &r.name == name);
        let upstream = local.and_then(|r| r.upstream.as_deref()).map(|upstream| {
            // Prefer the remote-tracking ref (handles remotes with "/" in the branch).
            match self
                .refs
                .iter()
                .find(|r| r.kind == git_core::RefKind::RemoteBranch && r.name == upstream)
            {
                Some(r) => (
                    r.remote().unwrap_or_default().to_owned(),
                    r.local_name().to_owned(),
                ),
                None => match upstream.split_once('/') {
                    Some((remote, branch)) => (remote.to_owned(), branch.to_owned()),
                    None => (upstream.to_owned(), name.clone()),
                },
            }
        });
        Some((name.as_str(), upstream))
    }

    /// Readable name of `id`: a branch or tag pointing at it (local
    /// branches first), otherwise the short id.
    pub fn commit_name(&self, id: &str) -> String {
        self.ref_name(id)
            .unwrap_or_else(|| id[..id.len().min(7)].to_owned())
    }

    /// Name of the reference at commit `id`, local branches first, then
    /// remote branches, then tags.
    pub fn ref_name(&self, id: &str) -> Option<String> {
        let rank = |r: &&Reference| match r.kind {
            git_core::RefKind::LocalBranch => 0,
            git_core::RefKind::RemoteBranch => 1,
            git_core::RefKind::Tag => 2,
        };
        self.refs
            .iter()
            .filter(|r| r.target == id)
            .min_by_key(rank)
            .map(|r| r.name.clone())
    }

    /// Banner text for the operation in progress, like GitKraken's
    /// "Merging X into Y".
    pub fn state_banner(&self) -> Option<String> {
        use git_core::RepoState;
        let target = match &self.head {
            Head::Branch { name, .. } | Head::Unborn { name } => name.clone(),
            Head::Detached { .. } => "HEAD".to_owned(),
        };
        let picked = |verb: &str, commit: &Option<String>| match commit {
            Some(id) => {
                let short = &id[..id.len().min(7)];
                match self.commit(id) {
                    Some(c) => format!("{verb} {short} \"{}\"", c.summary),
                    None => format!("{verb} {short}"),
                }
            }
            None => format!("{verb} commits"),
        };
        Some(match &self.state {
            RepoState::Clean => return None,
            RepoState::Merging { merge_head } => {
                let source = self
                    .merge_message
                    .as_deref()
                    .and_then(merge_source)
                    .unwrap_or_else(|| self.commit_name(merge_head));
                format!("Merging {source} into {target}")
            }
            RepoState::Rebasing {
                branch, onto, step, ..
            } => {
                let mut text = format!("Rebasing {}", branch.as_deref().unwrap_or("HEAD"));
                if let Some(onto) = onto {
                    text.push_str(&format!(" onto {}", self.commit_name(onto)));
                }
                if let Some((current, total)) = step {
                    text.push_str(&format!(" (step {current} of {total})"));
                }
                text
            }
            RepoState::CherryPicking { commit } => picked("Cherry-picking", commit),
            RepoState::Reverting { commit } => picked("Reverting", commit),
        })
    }

    pub fn commit(&self, id: &str) -> Option<&Commit> {
        self.index.get(id).and_then(|&i| self.commits.get(i))
    }

    /// Whether `ancestor` is reachable from `descendant` (or equal), judged
    /// from the loaded history; `None` if that history is incomplete.
    pub fn is_ancestor(&self, ancestor: &str, descendant: &str) -> Option<bool> {
        let mut seen = std::collections::HashSet::new();
        let mut stack = vec![descendant];
        let mut complete = true;
        while let Some(id) = stack.pop() {
            if id == ancestor {
                return Some(true);
            }
            if !seen.insert(id) {
                continue;
            }
            match self.commit(id) {
                Some(commit) => stack.extend(commit.parents.iter().map(String::as_str)),
                None => complete = false,
            }
        }
        complete.then_some(false)
    }

    /// The stash `id` is drawn without an edge because its base commit is
    /// no longer in the (complete) history (finding #58).
    pub fn stash_base_missing(&self, id: &str) -> bool {
        !self.truncated
            && self.is_stash(id)
            && self
                .stashes
                .iter()
                .find(|s| s.id == id)
                .and_then(|s| s.base.as_deref())
                .is_some_and(|base| !self.index.contains_key(base))
    }

    /// Rows (indices into `commits`) that are `id` or descend from it,
    /// judged from the loaded history; `None` when `id` is not loaded. The
    /// display order is topological, so every descendant comes before `id`
    /// and one pass over the rows above it is enough. Works on the graph
    /// ids (plain arrays) instead of the commit ids: 100 000 rows take a
    /// few milliseconds (finding #58, `docs/PERFORMANCE.md`).
    pub fn descendant_rows(&self, id: &str) -> Option<Vec<bool>> {
        let &start = self.index.get(id)?;
        let graph = &self.graph;
        // Graph id → row; parents outside the loaded set stay unmapped.
        let mut row_of = vec![usize::MAX; graph.commits.len()];
        for (row, gid) in graph.order.iter().enumerate() {
            if let Some(slot) = row_of.get_mut(gid.index()) {
                *slot = row;
            }
        }
        let mut marked = vec![false; start + 1];
        if let Some(slot) = marked.get_mut(start) {
            *slot = true;
        }
        for row in (0..start).rev() {
            let hit = graph
                .order
                .get(row)
                .and_then(|gid| graph.commits.get(gid.index()))
                .is_some_and(|commit| {
                    commit.parents.iter().any(|p| {
                        row_of
                            .get(p.index())
                            .and_then(|&r| marked.get(r))
                            .copied()
                            .unwrap_or(false)
                    })
                });
            if let Some(slot) = marked.get_mut(row) {
                *slot = hit;
            }
        }
        Some(marked)
    }

    /// Merge commits reachable from `head` but not from `base` (flattened
    /// by a rebase onto `base`), judged from the loaded history.
    pub fn merges_between(&self, base: &str, head: &str) -> usize {
        let mut excluded = std::collections::HashSet::new();
        let mut stack = vec![base];
        while let Some(id) = stack.pop() {
            if excluded.insert(id) {
                if let Some(commit) = self.commit(id) {
                    stack.extend(commit.parents.iter().map(String::as_str));
                }
            }
        }
        let mut seen = std::collections::HashSet::new();
        let mut stack = vec![head];
        let mut merges = 0;
        while let Some(id) = stack.pop() {
            if excluded.contains(id) || !seen.insert(id) {
                continue;
            }
            if let Some(commit) = self.commit(id) {
                if commit.is_merge() {
                    merges += 1;
                }
                stack.extend(commit.parents.iter().map(String::as_str));
            }
        }
        merges
    }

    /// The checked-out branch (or detached HEAD) can be fast-forwarded to
    /// `target`: HEAD is a proper ancestor (unknown counts as possible; Git
    /// checks again).
    pub fn head_can_fast_forward(&self, target: &str) -> bool {
        match self.head.target() {
            Some(head) => head != target && self.is_ancestor(head, target) != Some(false),
            None => false,
        }
    }

    /// Lane color id of the row of commit `id`, if it is in the graph.
    pub fn lane_of(&self, id: &str) -> Option<u32> {
        let index = *self.index.get(id)?;
        self.layout.row(self.row_of(index)).map(|row| row.color.0)
    }

    /// Look of the pill of ref `name` of `kind` in a menu label (finding
    /// #64, ADR-064), like its pill in the graph: the lane color of the
    /// row of its commit (`None` if the ref or its commit has no row:
    /// hidden, not loaded); a remote branch combined with a same-named
    /// local branch on its commit takes the local branch's lane; a local
    /// branch combined like that shows the cloud icon.
    pub fn pill_look(
        &self,
        name: &str,
        kind: crate::overlay::PillKind,
    ) -> crate::overlay::PillLook {
        use crate::overlay::{PillKind, PillLook};
        use git_core::RefKind;
        let find =
            |kind: RefKind, name: &str| self.refs.iter().find(|r| r.kind == kind && r.name == name);
        let combined = |local: &Reference, remote: &Reference| {
            remote.local_name() == local.name && remote.target == local.target
        };
        match kind {
            PillKind::Head => PillLook {
                lane: match &self.head {
                    Head::Detached { target } => self.lane_of(target),
                    _ => None,
                },
                head: true,
                remote: false,
            },
            PillKind::Local => {
                let local = find(RefKind::LocalBranch, name);
                PillLook {
                    lane: local.and_then(|r| self.lane_of(&r.target)),
                    head: local.map_or(self.head.branch() == Some(name), |r| r.is_head),
                    remote: local.is_some_and(|local| {
                        self.refs
                            .iter()
                            .any(|r| r.kind == RefKind::RemoteBranch && combined(local, r))
                    }),
                }
            }
            PillKind::Remote => {
                let remote = find(RefKind::RemoteBranch, name);
                let local = remote.and_then(|remote| {
                    self.refs
                        .iter()
                        .find(|r| r.kind == RefKind::LocalBranch && combined(r, remote))
                });
                PillLook {
                    lane: local.or(remote).and_then(|r| self.lane_of(&r.target)),
                    head: false,
                    remote: false,
                }
            }
            PillKind::Tag => PillLook {
                lane: find(RefKind::Tag, name).and_then(|r| self.lane_of(&r.target)),
                head: false,
                remote: false,
            },
        }
    }

    pub fn refs_at(&self, index: usize) -> impl Iterator<Item = &Reference> {
        self.refs_by_commit
            .get(&index)
            .into_iter()
            .flatten()
            .filter_map(|&r| self.refs.get(r))
    }
}

/// Merged branch named in the first line of a default merge message
/// ("Merge branch 'x'", "Merge remote-tracking branch 'origin/x'", ...).
fn merge_source(message: &str) -> Option<String> {
    let first = message.lines().next()?;
    let rest = [
        "Merge branch '",
        "Merge remote-tracking branch '",
        "Merge tag '",
    ]
    .iter()
    .find_map(|prefix| first.strip_prefix(prefix))?;
    let (name, tail) = rest.split_once('\'')?;
    // "Merge branch 'main' of <url>" (git pull) names the remote's branch;
    // the remote-tracking ref at MERGE_HEAD is the better name then.
    (!tail.starts_with(" of ")).then(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use git_core::{ChangeKind, FileChange, RefKind};

    fn commit(id: &str, parents: &[&str], time: i64) -> Commit {
        Commit {
            id: id.into(),
            parents: parents.iter().map(|p| p.to_string()).collect(),
            summary: format!("commit {id}"),
            body: String::new(),
            author: "A".into(),
            email: "a@example.com".into(),
            author_time: time,
            commit_time: time,
            committer: String::new(),
        }
    }

    fn reference(name: &str, target: &str) -> Reference {
        Reference {
            name: name.into(),
            kind: RefKind::LocalBranch,
            target: target.into(),
            is_head: name == "main",
            upstream: None,
            ahead_behind: None,
        }
    }

    fn dirty() -> WorkingTree {
        WorkingTree {
            unstaged: vec![FileChange {
                path: "a".into(),
                kind: ChangeKind::Modified,
                old_path: None,
            }],
            staged: Vec::new(),
        }
    }

    #[test]
    fn ancestry_from_the_loaded_history() {
        // d (merge of b and c) -> b -> a; c -> a; x has a parent that is not loaded.
        let log = Log {
            commits: vec![
                commit("x", &["missing"], 50),
                commit("d", &["b", "c"], 40),
                commit("c", &["a"], 30),
                commit("b", &["a"], 20),
                commit("a", &[], 10),
            ],
            truncated: false,
        };
        let head = Head::Branch {
            name: "main".into(),
            target: "b".into(),
        };
        let snapshot =
            RepoSnapshot::build(log, head, Vec::new(), Vec::new(), WorkingTree::default()).unwrap();
        assert_eq!(snapshot.is_ancestor("a", "d"), Some(true));
        assert_eq!(snapshot.is_ancestor("c", "d"), Some(true));
        assert_eq!(snapshot.is_ancestor("d", "d"), Some(true));
        assert_eq!(snapshot.is_ancestor("c", "b"), Some(false));
        assert_eq!(snapshot.is_ancestor("a", "x"), None, "history incomplete");
        // Descendant rows agree with `is_ancestor` (finding #58).
        let rows = snapshot.descendant_rows("b").unwrap();
        let marked: Vec<&str> = snapshot
            .commits
            .iter()
            .enumerate()
            .filter(|(i, _)| rows.get(*i) == Some(&true))
            .map(|(_, c)| c.id.as_str())
            .collect();
        assert_eq!(marked, ["d", "b"]);
        assert_eq!(snapshot.descendant_rows("missing"), None);
        assert!(snapshot.head_can_fast_forward("d"));
        assert!(!snapshot.head_can_fast_forward("b"), "already there");
        assert!(!snapshot.head_can_fast_forward("c"), "diverged");
        assert!(snapshot.head_can_fast_forward("x"), "unknown: Git decides");
    }

    #[test]
    fn orders_commits_topologically_and_indexes_them() {
        // Input newest-first by time, but "c" has clock skew (older than its parent "b").
        let log = Log {
            commits: vec![
                commit("b", &["a"], 30),
                commit("a", &[], 20),
                commit("c", &["b"], 10),
            ],
            truncated: false,
        };
        let head = Head::Branch {
            name: "main".into(),
            target: "c".into(),
        };
        let snapshot = RepoSnapshot::build(
            log,
            head,
            vec![reference("main", "c")],
            Vec::new(),
            WorkingTree::default(),
        )
        .unwrap();

        let ids: Vec<_> = snapshot.commits.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["c", "b", "a"]);
        assert_eq!(snapshot.index["a"], 2);
        assert_eq!(snapshot.layout.len(), 3);
        assert!(!snapshot.has_wip);
        assert_eq!(
            snapshot
                .refs_at(0)
                .map(|r| r.name.as_str())
                .collect::<Vec<_>>(),
            ["main"]
        );
        assert_eq!(snapshot.refs_at(1).count(), 0);
    }

    /// Finding #64: menu pills take the lane color of the row of their
    /// commit, like the graph; combined pills the local branch's lane;
    /// refs without a row the fallback (`None`).
    #[test]
    fn pill_look_follows_the_graph() {
        use crate::overlay::{PillKind, PillLook};
        // c (main) -> a; b (topic, origin/topic, v1) -> a.
        let log = Log {
            commits: vec![
                commit("c", &["a"], 3),
                commit("b", &["a"], 2),
                commit("a", &[], 1),
            ],
            truncated: false,
        };
        let head = Head::Branch {
            name: "main".into(),
            target: "c".into(),
        };
        let mut remote = reference("origin/topic", "b");
        remote.kind = RefKind::RemoteBranch;
        let mut other = reference("origin/main", "a");
        other.kind = RefKind::RemoteBranch;
        let mut tag = reference("v1", "b");
        tag.kind = RefKind::Tag;
        let mut gone = reference("old", "unloaded");
        gone.kind = RefKind::LocalBranch;
        let refs = vec![
            reference("main", "c"),
            reference("topic", "b"),
            remote,
            other,
            tag,
            gone,
        ];
        let snapshot =
            RepoSnapshot::build(log, head, refs, Vec::new(), WorkingTree::default()).unwrap();
        let lane = |id: &str| {
            let row = snapshot.row_of(snapshot.index[id]);
            Some(snapshot.layout.row(row).unwrap().color.0)
        };
        assert_ne!(lane("c"), lane("b"), "two lanes");
        assert_eq!(
            snapshot.pill_look("main", PillKind::Local),
            PillLook {
                lane: lane("c"),
                head: true,
                remote: false
            }
        );
        // Combined with origin/topic on its commit: cloud icon; the remote
        // branch takes the local branch's lane.
        assert_eq!(
            snapshot.pill_look("topic", PillKind::Local),
            PillLook {
                lane: lane("b"),
                head: false,
                remote: true
            }
        );
        assert_eq!(
            snapshot.pill_look("origin/topic", PillKind::Remote).lane,
            lane("b")
        );
        // A remote branch without a local one: the lane of its commit.
        assert_eq!(
            snapshot.pill_look("origin/main", PillKind::Remote).lane,
            lane("a")
        );
        assert_eq!(snapshot.pill_look("v1", PillKind::Tag).lane, lane("b"));
        // No row (commit not loaded) or unknown: fallback.
        assert_eq!(
            snapshot.pill_look("old", PillKind::Local),
            PillLook::default()
        );
        assert_eq!(
            snapshot.pill_look("nope", PillKind::Remote),
            PillLook::default()
        );
        assert_eq!(snapshot.pill_look("HEAD", PillKind::Head).lane, None);
        // The same color id the graph row uses for its pill.
        assert_eq!(
            snapshot.lane_of("b"),
            snapshot.layout.row(snapshot.row_of(1)).map(|r| r.color.0)
        );

        let detached = RepoSnapshot::build(
            Log {
                commits: vec![commit("a", &[], 1)],
                truncated: false,
            },
            Head::Detached { target: "a".into() },
            Vec::new(),
            Vec::new(),
            dirty(),
        )
        .unwrap();
        // With the WIP row the commit is in row 1.
        assert_eq!(
            detached.pill_look("HEAD", PillKind::Head),
            PillLook {
                lane: detached.layout.row(1).map(|r| r.color.0),
                head: true,
                remote: false
            }
        );
    }

    fn two_branches() -> RepoSnapshot {
        let log = Log {
            commits: vec![commit("b", &["a"], 2), commit("a", &[], 1)],
            truncated: false,
        };
        let head = Head::Branch {
            name: "main".into(),
            target: "a".into(),
        };
        let mut topic = reference("topic", "b");
        topic.kind = RefKind::LocalBranch;
        let mut remote = reference("origin/topic", "b");
        remote.kind = RefKind::RemoteBranch;
        let refs = vec![remote, topic, reference("main", "a")];
        RepoSnapshot::build(log, head, refs, Vec::new(), WorkingTree::default()).unwrap()
    }

    #[test]
    fn banner_names_the_operation_like_gitkraken() {
        use git_core::RepoState;
        let mut s = two_branches();
        assert_eq!(s.state_banner(), None);

        s.state = RepoState::Merging {
            merge_head: "b".into(),
        };
        assert_eq!(s.state_banner().unwrap(), "Merging topic into main");
        s.merge_message = Some("Merge remote-tracking branch 'origin/topic'\n".into());
        assert_eq!(s.state_banner().unwrap(), "Merging origin/topic into main");

        s.state = RepoState::Rebasing {
            branch: Some("topic".into()),
            onto: Some("a".into()),
            step: Some((2, 5)),
            commit: None,
        };
        assert_eq!(
            s.state_banner().unwrap(),
            "Rebasing topic onto main (step 2 of 5)"
        );

        s.state = RepoState::CherryPicking {
            commit: Some("b".into()),
        };
        assert_eq!(s.state_banner().unwrap(), "Cherry-picking b \"commit b\"");
        s.state = RepoState::Reverting { commit: None };
        assert_eq!(s.state_banner().unwrap(), "Reverting commits");
    }

    #[test]
    fn merge_source_reads_default_messages() {
        assert_eq!(merge_source("Merge branch 'x' into y"), Some("x".into()));
        assert_eq!(merge_source("Merge tag 'v1'"), Some("v1".into()));
        assert_eq!(merge_source("Custom message"), None);
        assert_eq!(merge_source("Merge branch 'main' of https://x/y.git"), None);
    }

    #[test]
    fn dirty_worktree_adds_wip_row() {
        let log = Log {
            commits: vec![commit("a", &[], 1)],
            truncated: false,
        };
        let head = Head::Branch {
            name: "main".into(),
            target: "a".into(),
        };
        let snapshot = RepoSnapshot::build(log, head, Vec::new(), Vec::new(), dirty()).unwrap();
        assert!(snapshot.has_wip);
        assert_eq!(snapshot.layout.len(), 2);
        assert_eq!(snapshot.row_of(0), 1);
    }

    #[test]
    fn missing_parents_stay_distinct() {
        // Truncated history: two commits with different parents outside the set.
        let log = Log {
            commits: vec![commit("m", &["x", "y"], 3)],
            truncated: true,
        };
        let snapshot = RepoSnapshot::build(
            log,
            Head::Detached { target: "m".into() },
            Vec::new(),
            Vec::new(),
            WorkingTree::default(),
        )
        .unwrap();
        // Two separate open lanes, not one merged lane.
        assert_eq!(snapshot.layout.row(0).unwrap().width, 2);
        assert!(snapshot.truncated);
    }

    #[test]
    fn branch_label_shows_detached_head() {
        let snapshot = RepoSnapshot::build(
            Log::default(),
            Head::Detached {
                target: "0123456789abcdef".into(),
            },
            Vec::new(),
            Vec::new(),
            WorkingTree::default(),
        )
        .unwrap();
        assert_eq!(snapshot.branch_label(), "HEAD (0123456)");
    }

    #[test]
    fn status_refresh_reuses_history_and_toggles_the_wip_row() {
        let log = Log {
            commits: vec![commit("b", &["a"], 2), commit("a", &[], 1)],
            truncated: false,
        };
        let head = Head::Branch {
            name: "main".into(),
            target: "b".into(),
        };
        let clean =
            RepoSnapshot::build(log, head, Vec::new(), Vec::new(), WorkingTree::default()).unwrap();
        assert!(!clean.has_wip);

        let dirty = clean.with_working_tree(dirty()).unwrap();
        assert!(dirty.has_wip);
        assert_eq!(dirty.layout.len(), 3);
        assert!(Arc::ptr_eq(&clean.commits, &dirty.commits));
        // WIP row is connected to HEAD (dashed edge into row 1).
        let wip = dirty.layout.row(0).unwrap();
        assert!(wip
            .segments
            .iter()
            .any(|s| matches!(s, git_graph::Segment::FromNode { dashed: true, .. })));

        let still_dirty = dirty.with_working_tree(dirty.working_tree.clone()).unwrap();
        assert!(Arc::ptr_eq(&dirty.layout, &still_dirty.layout));

        let clean_again = dirty.with_working_tree(WorkingTree::default()).unwrap();
        assert_eq!(clean_again.layout.len(), 2);
    }

    #[test]
    fn stashes_become_dashed_rows_on_their_base() {
        let log = Log {
            commits: vec![commit("b", &["a"], 20), commit("a", &[], 10)],
            truncated: false,
        };
        let stash = Stash {
            index: 0,
            message: "WIP on main: b".into(),
            id: "s".into(),
            base: Some("a".into()),
            time: 30,
            author: "A".into(),
        };
        let head = Head::Branch {
            name: "main".into(),
            target: "b".into(),
        };
        let snapshot =
            RepoSnapshot::build(log, head, Vec::new(), vec![stash], WorkingTree::default())
                .unwrap();
        let ids: Vec<_> = snapshot.commits.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["s", "b", "a"], "newest first");
        assert!(snapshot.is_stash("s"));
        assert_eq!(snapshot.commit_count(), 2);
        let stash_row = snapshot.layout.row(0).unwrap();
        assert!(stash_row
            .segments
            .iter()
            .any(|s| matches!(s, git_graph::Segment::FromNode { dashed: true, .. })));
    }

    /// Finding #58: a stash whose base commit is not in the history.
    fn orphan_stash(truncated: bool, base: &str) -> RepoSnapshot {
        let log = Log {
            commits: vec![commit("b2", &["a"], 20), commit("a", &[], 10)],
            truncated,
        };
        let stash = Stash {
            index: 0,
            message: "WIP on main: b".into(),
            id: "s".into(),
            base: Some(base.into()),
            time: 30,
            author: "A".into(),
        };
        let head = Head::Branch {
            name: "main".into(),
            target: "b2".into(),
        };
        RepoSnapshot::build(log, head, Vec::new(), vec![stash], WorkingTree::default()).unwrap()
    }

    fn dashed_rows(snapshot: &RepoSnapshot) -> Vec<usize> {
        (0..snapshot.layout.len())
            .filter(|&i| {
                snapshot.layout.row(i).unwrap().segments.iter().any(|s| {
                    matches!(
                        s,
                        git_graph::Segment::FromNode { dashed: true, .. }
                            | git_graph::Segment::Through { dashed: true, .. }
                            | git_graph::Segment::IntoNode { dashed: true, .. }
                    )
                })
            })
            .collect()
    }

    #[test]
    fn stash_without_its_base_has_no_edge() {
        // Complete history without the base: no line below the stash.
        let gone = orphan_stash(false, "b");
        assert!(gone.is_stash("s"));
        assert!(gone.stash_base_missing("s"));
        assert!(dashed_rows(&gone).is_empty(), "{:?}", dashed_rows(&gone));
        assert!(!gone.stash_base_missing("b2"));
        // The stash row keeps its base for apply, pop and drop.
        assert_eq!(gone.stashes[0].base.as_deref(), Some("b"));
        // A history cut off by the limit keeps the edge as before.
        let cut = orphan_stash(true, "b");
        assert!(!cut.stash_base_missing("s"));
        assert!(!dashed_rows(&cut).is_empty());
        // A base in the history keeps its dashed line.
        let kept = orphan_stash(false, "a");
        assert!(!kept.stash_base_missing("s"));
        let rows = dashed_rows(&kept);
        assert!(rows.contains(&0) && rows.len() >= 2, "{rows:?}");
    }

    /// Finding #58 end to end: a stash on HEAD, the commit before it
    /// edited (only on the branch): the stash row has no line and carries
    /// the note; the stash still applies.
    #[test]
    fn stash_after_editing_the_commit_below_it() {
        let repo = crate::test_repo::TestRepo::new();
        repo.git(&["config", "user.name", "Gitloom Test"]);
        repo.git(&["config", "user.email", "test@example.com"]);
        repo.commit("a.txt", "1\n", "One");
        let target = repo.commit("a.txt", "2\n", "Two");
        repo.commit("a.txt", "3\n", "Three");
        repo.write("a.txt", "dirty\n");
        repo.git(&["stash", "push", "--quiet"]);
        let cli = git_core::CliBackend::new(repo.path());
        assert_eq!(git_core::reword::edit_block(&cli, &target).unwrap(), None);
        git_core::reword::reword_unpushed(&cli, &target, "Two, reworded").unwrap();

        let backend = git_core::GixBackend::discover(repo.path()).unwrap();
        let snapshot = RepoSnapshot::load(&backend).unwrap();
        assert!(!snapshot.truncated, "the log is complete");
        let stash = snapshot.stashes[0].id.clone();
        assert!(snapshot.stash_base_missing(&stash));
        let row = snapshot.index[&stash];
        assert!(
            snapshot
                .layout
                .row(row)
                .unwrap()
                .segments
                .iter()
                .all(|s| !matches!(s, git_graph::Segment::FromNode { .. })),
            "no line below the stash node"
        );
        assert!(dashed_rows(&snapshot).iter().all(|&r| r <= row));
        git_core::apply_stash(&cli, &stash, false).unwrap();
        assert_eq!(
            std::fs::read(repo.path().join("a.txt")).unwrap(),
            b"dirty\n"
        );
    }

    #[test]
    fn empty_repository() {
        let snapshot = RepoSnapshot::build(
            Log::default(),
            Head::Unborn {
                name: "main".into(),
            },
            Vec::new(),
            Vec::new(),
            dirty(),
        )
        .unwrap();
        assert!(snapshot.commits.is_empty());
        assert_eq!(snapshot.layout.len(), 1);
    }

    /// main: m2 → m1 → base; topic: t1 → base; merged: g → (m1, t0) with
    /// t0 → base; a stash on t1; tag v1 on t1.
    fn branches() -> RepoSnapshot {
        let log = Log {
            commits: vec![
                commit("g", &["m1", "t0"], 70),
                commit("m2", &["m1"], 60),
                commit("t1", &["base"], 50),
                commit("t0", &["base"], 40),
                commit("m1", &["base"], 30),
                commit("base", &[], 10),
            ],
            truncated: false,
        };
        let mut refs = vec![
            reference("main", "m2"),
            reference("topic", "t1"),
            reference("merged", "g"),
        ];
        refs.push(Reference {
            kind: RefKind::Tag,
            ..reference("v1", "t1")
        });
        let stash = Stash {
            index: 0,
            message: "WIP on topic".into(),
            id: "s".into(),
            base: Some("t1".into()),
            time: 55,
            author: "A".into(),
        };
        let head = Head::Branch {
            name: "main".into(),
            target: "m2".into(),
        };
        RepoSnapshot::build(log, head, refs, vec![stash], WorkingTree::default()).unwrap()
    }

    fn ids(snapshot: &RepoSnapshot) -> Vec<&str> {
        let mut ids: Vec<&str> = snapshot.commits.iter().map(|c| c.id.as_str()).collect();
        ids.sort_unstable();
        ids
    }

    fn filter(hidden: &[&str], soloed: &[&str]) -> crate::ref_filter::RefFilter {
        let mut filter = crate::ref_filter::RefFilter::default();
        for name in hidden {
            filter.toggle_hidden(name, RefKind::LocalBranch);
        }
        for name in soloed {
            filter.toggle_soloed(name, RefKind::LocalBranch);
        }
        filter
    }

    #[test]
    fn hidden_branches_leave_the_graph() {
        let full = branches();
        assert_eq!(full.commits.len(), 7, "six commits and the stash");

        // Hiding topic drops t1 and its stash; the tag on t1 stays in refs.
        let hidden = full.with_filter(&filter(&["topic"], &[])).unwrap();
        assert_eq!(ids(&hidden), ["base", "g", "m1", "m2", "t0"]);
        assert!(
            hidden.refs.iter().any(|r| r.name == "v1"),
            "sidebar keeps all refs"
        );
        assert!(!hidden
            .refs_by_commit
            .values()
            .flatten()
            .any(|&r| hidden.refs[r].name == "v1"));
        assert!(hidden.stashes.is_empty());
        assert_eq!(hidden.layout.len(), hidden.commits.len());

        // Merges bring in both parents: merged keeps t0.
        let merged_only = full.with_filter(&filter(&[], &["merged"])).unwrap();
        assert_eq!(
            ids(&merged_only),
            ["base", "g", "m1", "m2", "t0"],
            "plus HEAD (main)"
        );

        // Solo plus hide: hidden wins; HEAD stays.
        let nothing = full.with_filter(&filter(&["topic"], &["topic"])).unwrap();
        assert_eq!(
            ids(&nothing),
            ["base", "m1", "m2"],
            "nothing visible but HEAD"
        );

        // Back to everything, from the filtered snapshot.
        let all = nothing.with_filter(&filter(&[], &[])).unwrap();
        assert_eq!(all.commits.len(), 7);
        assert!(all.unfiltered.is_none());
        assert_eq!(all.applied_filter, crate::ref_filter::RefFilter::default());
        assert_eq!(nothing.applied_filter, filter(&["topic"], &["topic"]));
    }

    #[test]
    fn filtering_keeps_the_current_working_tree() {
        let full = branches();
        let hidden = full.with_filter(&filter(&["topic"], &[])).unwrap();
        let dirty_hidden = hidden.with_working_tree(dirty()).unwrap();
        assert!(dirty_hidden.has_wip);
        // Showing everything again uses the newer working tree.
        let all = dirty_hidden.with_filter(&filter(&[], &[])).unwrap();
        assert!(all.has_wip);
        assert_eq!(all.layout.len(), all.commits.len() + 1);
    }

    #[test]
    fn filtering_keeps_the_identity() {
        let mut full = branches();
        full.identity.email = Some(git_core::ConfigValue {
            value: "ana@x.org".into(),
            origin: git_core::ConfigOrigin::Local,
        });
        full.ssh = git_core::SshConfig::from_value(Some(("ssh -v", git_core::ConfigOrigin::Local)));
        let hidden = full.with_filter(&filter(&["topic"], &[])).unwrap();
        assert_eq!(hidden.identity, full.identity);
        assert_eq!(hidden.ssh, full.ssh);
    }
}

/// Acceptance M5-08: hide/solo toggle on 100 000 commits < 200 ms
/// including the layout.
/// `cargo test --release -p gitloom filter_speed -- --ignored --nocapture`
#[cfg(test)]
mod filter_perf {
    use super::*;

    #[test]
    #[ignore = "timing; run in release"]
    fn filter_speed() {
        // Two long branches from a common root plus merges every 1 000 commits.
        let count = 100_000usize;
        let mut commits = Vec::with_capacity(count);
        for i in 0..count {
            let id = format!("c{i}");
            let mut parents = Vec::new();
            if i + 2 < count {
                parents.push(format!("c{}", i + 2));
            }
            if i % 1000 == 0 && i + 3 < count {
                parents.push(format!("c{}", i + 3));
            }
            commits.push(Commit {
                id,
                parents,
                summary: format!("commit {i}"),
                body: String::new(),
                author: "A".into(),
                email: String::new(),
                author_time: (count - i) as i64,
                commit_time: (count - i) as i64,
                committer: String::new(),
            });
        }
        let branch = |name: &str, target: &str| Reference {
            name: name.into(),
            kind: git_core::RefKind::LocalBranch,
            target: target.into(),
            is_head: name == "main",
            upstream: None,
            ahead_behind: None,
        };
        let refs = vec![branch("main", "c0"), branch("side", "c1")];
        let head = Head::Branch {
            name: "main".into(),
            target: "c0".into(),
        };
        let full = RepoSnapshot::build(
            Log {
                commits,
                truncated: false,
            },
            head,
            refs,
            Vec::new(),
            WorkingTree::default(),
        )
        .unwrap();
        let mut filter = crate::ref_filter::RefFilter::default();
        filter.toggle_hidden("side", git_core::RefKind::LocalBranch);

        let start = std::time::Instant::now();
        let hidden = full.with_filter(&filter).unwrap();
        let hide = start.elapsed();
        let start = std::time::Instant::now();
        let shown = hidden
            .with_filter(&crate::ref_filter::RefFilter::default())
            .unwrap();
        let show = start.elapsed();
        eprintln!(
            "hide: {hide:?} ({} rows), show again: {show:?} ({} rows)",
            hidden.commits.len(),
            shown.commits.len()
        );
        assert!(hide.as_millis() < 200 && show.as_millis() < 200);
    }
}

/// M5-14: search, hide/solo toggle and palette filter on a real repository.
/// `GITLOOM_PERF_REPO=<path> cargo test -p gitloom --release m5_timings -- --ignored --nocapture`
#[cfg(test)]
mod m5_perf {
    use super::*;
    use std::time::Instant;

    #[test]
    #[ignore = "manual timing, needs GITLOOM_PERF_REPO"]
    fn m5_timings() {
        let Ok(path) = std::env::var("GITLOOM_PERF_REPO") else {
            return;
        };
        let backend = git_core::GixBackend::discover(path).unwrap();
        let snapshot = RepoSnapshot::load(&backend).unwrap();
        eprintln!(
            "{} commits, {} refs",
            snapshot.commits.len(),
            snapshot.refs.len()
        );

        for query in [
            "module 7",
            "Change 99999",
            "dev3@",
            "no such text",
            "deadbeef",
        ] {
            let start = Instant::now();
            let found = crate::search::matches(&snapshot.commits, query).len();
            eprintln!(
                "search {query:>14}: {:?} ({found} matches)",
                start.elapsed()
            );
        }

        // Hide the first non-HEAD branch, then show everything again.
        let branch = snapshot
            .refs
            .iter()
            .find(|r| r.kind == git_core::RefKind::LocalBranch && !r.is_head)
            .map(|r| r.name.clone());
        if let Some(branch) = branch {
            let mut filter = crate::ref_filter::RefFilter::default();
            filter.toggle_hidden(&branch, git_core::RefKind::LocalBranch);
            let start = Instant::now();
            let hidden = snapshot.with_filter(&filter).unwrap();
            let hide = start.elapsed();
            let mut solo = crate::ref_filter::RefFilter::default();
            solo.toggle_soloed(&branch, git_core::RefKind::LocalBranch);
            let start = Instant::now();
            let soloed = snapshot.with_filter(&solo).unwrap();
            let solo_time = start.elapsed();
            let start = Instant::now();
            let _ = hidden.with_filter(&Default::default()).unwrap();
            let show = start.elapsed();
            eprintln!(
                "hide {branch}: {hide:?} ({} rows); solo: {solo_time:?} ({} rows); show all: {show:?}",
                hidden.commits.len(),
                soloed.commits.len()
            );
        }

        // Palette file list: the repository's files repeated to 100 000 paths.
        let cli = git_core::CliBackend::new(backend.path());
        let files = git_core::tracked_files(&cli, "HEAD", &git_core::CancelToken::new()).unwrap();
        let entries: Vec<crate::palette::Entry> = files
            .iter()
            .cycle()
            .take(100_000)
            .enumerate()
            .map(|(i, f)| {
                let path = format!("{i}/{f}");
                crate::palette::Entry::new(path.clone(), crate::palette::Target::File(path))
            })
            .collect();
        let mut palette = crate::palette::Palette::new(crate::palette::Mode::Files, entries);
        for query in ["hot", "src f1", "big.txt"] {
            let start = Instant::now();
            palette.set_query(query.into());
            eprintln!("palette {query:>8}: {:?}", start.elapsed());
        }
    }
}

/// Manual memory check against a large repository:
/// `GITLOOM_PERF_REPO=<path> cargo test -p gitloom --release snapshot_memory -- --ignored --nocapture`
#[cfg(test)]
mod perf {
    use super::*;

    fn rss_kb() -> u64 {
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| {
                s.lines()
                    .find(|l| l.starts_with("VmRSS:"))
                    .and_then(|l| l.split_whitespace().nth(1)?.parse().ok())
            })
            .unwrap_or(0)
    }

    /// Restores a file's content when dropped, also after a failed check.
    struct Restore(std::path::PathBuf, Vec<u8>);

    impl Drop for Restore {
        fn drop(&mut self) {
            let _ = std::fs::write(&self.0, &self.1);
        }
    }

    /// Status refresh as the watcher triggers it after one file changed:
    /// working tree status plus the snapshot update (history reused).
    /// Modifies `README.md` of the repository and restores it afterwards.
    #[test]
    #[ignore = "manual timing, needs GITLOOM_PERF_REPO"]
    fn status_refresh_after_one_change() {
        let Ok(path) = std::env::var("GITLOOM_PERF_REPO") else {
            return;
        };
        let backend = git_core::GixBackend::discover(path).unwrap();
        let snapshot = RepoSnapshot::load(&backend).unwrap();
        let readme = backend.path().join("README.md");
        let original = std::fs::read(&readme).unwrap();
        let _restore = Restore(readme.clone(), original.clone());

        let mut times = Vec::new();
        for run in 0..7 {
            let mut changed = original.clone();
            changed.extend_from_slice(format!("\nperf run {run}\n").as_bytes());
            std::fs::write(&readme, &changed).unwrap();
            let start = std::time::Instant::now();
            let tree = backend.working_tree().unwrap();
            let updated = snapshot.with_working_tree(tree).unwrap();
            times.push(start.elapsed());
            assert_eq!(updated.working_tree.unstaged.len(), 1);
        }
        times.sort();
        eprintln!(
            "status refresh after one change: median {:?} (min {:?}, max {:?})",
            times[times.len() / 2],
            times[0],
            times[times.len() - 1]
        );
    }

    #[test]
    #[ignore = "manual memory check, needs GITLOOM_PERF_REPO"]
    fn snapshot_memory() {
        let Ok(path) = std::env::var("GITLOOM_PERF_REPO") else {
            return;
        };
        let before = rss_kb();
        let backend = git_core::GixBackend::discover(path).unwrap();
        let start = std::time::Instant::now();
        let snapshot = RepoSnapshot::load(&backend).unwrap();
        let elapsed = start.elapsed();
        let after = rss_kb();

        let text: usize = snapshot
            .commits
            .iter()
            .map(|c| c.summary.len() + c.body.len() + c.author.len() + c.email.len())
            .sum();
        let bodies: usize = snapshot.commits.iter().map(|c| c.body.len()).sum();
        let segments: usize = snapshot.layout.rows().map(|r| r.segments.len()).sum();
        eprintln!(
            "snapshot of {} commits in {elapsed:?}: RSS +{} MB, text {} MB (bodies {} MB), \
             {segments} segments if stored per row ({} MB), max width {}",
            snapshot.commits.len(),
            (after.saturating_sub(before)) / 1024,
            text / 1_000_000,
            bodies / 1_000_000,
            segments * std::mem::size_of::<git_graph::Segment>() / 1_000_000,
            snapshot.layout.max_width,
        );
    }
}

/// "<type> · <name> (from the merge message)", "… (inferred from the
/// history)", "Branch type unknown" (M13-04).
pub fn flow_tooltip(segment: &git_graph::flow::FlowSegment) -> String {
    use git_graph::flow::FlowSource;
    let what = match &segment.name {
        Some(name) => format!("{} · {name}", segment.kind.label()),
        None => segment.kind.label().to_owned(),
    };
    match segment.source {
        FlowSource::LiveRef => what,
        FlowSource::MergeMessage => format!("{what} (from the merge message)"),
        FlowSource::Topology => format!("{what} (inferred from the history)"),
        FlowSource::Unknown => "Branch type unknown".to_owned(),
    }
}

/// The Git flow classification on a real repository (M13-01): the classic
/// diagram built with the `git` CLI, topic branches deleted after
/// finishing.
#[cfg(test)]
pub(crate) mod flow_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    /// The classic diagram: v1.0 on main, develop, feature/a and feature/b
    /// merged into develop, release/2.0 into main and develop, hotfix/2.1
    /// into both; topic branches deleted. Loaded with Git flow defaults.
    pub(crate) fn classic_snapshot() -> (crate::test_repo::TestRepo, super::RepoSnapshot) {
        let repo = classic_repo();
        let backend = git_core::GixBackend::discover(repo.path()).unwrap();
        let mut snapshot = super::RepoSnapshot::load(&backend).unwrap();
        snapshot.flow = Some(git_core::FlowConfig::defaults(&["main"]));
        (repo, snapshot)
    }

    fn classic_repo() -> crate::test_repo::TestRepo {
        let repo = crate::test_repo::TestRepo::new();
        repo.commit("a.txt", "1\n", "v1.0");
        repo.git(&["switch", "--quiet", "-c", "develop"]);
        repo.commit("d.txt", "1\n", "develop work");
        for feature in ["a", "b"] {
            repo.git(&[
                "switch",
                "--quiet",
                "-c",
                &format!("feature/{feature}"),
                "develop",
            ]);
            repo.commit(
                &format!("feature-{feature}.txt"),
                "1\n",
                &format!("feature {feature}"),
            );
            repo.git(&["switch", "--quiet", "develop"]);
            repo.merge(
                &format!("feature/{feature}"),
                &format!("Merge branch 'feature/{feature}' into develop"),
            );
            repo.git(&["branch", "-D", &format!("feature/{feature}")]);
        }
        repo.git(&["switch", "--quiet", "-c", "release/2.0", "develop"]);
        repo.commit("version.txt", "2.0\n", "bump 2.0");
        repo.git(&["switch", "--quiet", "main"]);
        repo.merge("release/2.0", "Merge branch 'release/2.0'");
        repo.git(&["switch", "--quiet", "develop"]);
        repo.merge("release/2.0", "Merge branch 'release/2.0' into develop");
        repo.git(&["branch", "-D", "release/2.0"]);
        repo.git(&["switch", "--quiet", "-c", "hotfix/2.1", "main"]);
        repo.commit("fix.txt", "1\n", "fix 2.1");
        repo.git(&["switch", "--quiet", "main"]);
        repo.merge("hotfix/2.1", "Merge branch 'hotfix/2.1'");
        repo.git(&["switch", "--quiet", "develop"]);
        repo.merge("hotfix/2.1", "Merge branch 'hotfix/2.1' into develop");
        repo.git(&["branch", "-D", "hotfix/2.1"]);
        repo
    }

    #[test]
    fn classic_git_flow_history_with_deleted_branches() {
        let (_repo, snapshot) = classic_snapshot();
        let result = snapshot.flow_classification().unwrap();
        let mut seen: Vec<String> = snapshot
            .commits
            .iter()
            .zip(&snapshot.graph.order)
            .map(|(commit, id)| {
                let segment = result.segment_of(*id).unwrap();
                format!(
                    "{} → {}/{}",
                    commit.summary,
                    segment.kind.label(),
                    segment.name.as_deref().unwrap_or("-")
                )
            })
            .collect();
        seen.sort();
        assert_eq!(
            seen,
            [
                "Merge branch 'feature/a' into develop → development/develop",
                "Merge branch 'feature/b' into develop → development/develop",
                "Merge branch 'hotfix/2.1' into develop → development/develop",
                "Merge branch 'hotfix/2.1' → production/main",
                "Merge branch 'release/2.0' into develop → development/develop",
                "Merge branch 'release/2.0' → production/main",
                "bump 2.0 → release/release/2.0",
                "develop work → development/develop",
                "feature a → feature/feature/a",
                "feature b → feature/feature/b",
                "fix 2.1 → hotfix/hotfix/2.1",
                "v1.0 → production/main",
            ]
        );
    }

    #[test]
    fn faded_labels_and_tooltips() {
        use git_graph::flow::{FlowKind, FlowSegment, FlowSource};
        let (_repo, snapshot) = classic_snapshot();
        let flow = snapshot.with_flow_layout(true).unwrap();
        let at = |summary: &str| {
            flow.commits
                .iter()
                .position(|c| c.summary == summary)
                .unwrap()
        };
        // Tips of deleted branches get their name; live branches none.
        assert_eq!(
            flow.flow_label(at("feature a")).as_deref(),
            Some("feature/a")
        );
        assert_eq!(
            flow.flow_label(at("bump 2.0")).as_deref(),
            Some("release/2.0")
        );
        assert_eq!(
            flow.flow_label(at("fix 2.1")).as_deref(),
            Some("hotfix/2.1")
        );
        assert_eq!(flow.flow_label(at("develop work")), None);
        assert_eq!(
            flow.flow_tooltip(at("feature a")).as_deref(),
            Some("feature · feature/a (from the merge message)")
        );
        assert_eq!(
            flow.flow_tooltip(at("develop work")).as_deref(),
            Some("development · develop")
        );
        // Off: nothing.
        assert_eq!(snapshot.flow_label(at("feature a")), None);
        assert_eq!(snapshot.flow_tooltip(at("feature a")), None);
        // Topology and unknown texts.
        let segment = |kind, name: Option<&str>, source| FlowSegment {
            tip: git_graph::Id(0),
            kind,
            name: name.map(str::to_owned),
            source,
        };
        assert_eq!(
            super::flow_tooltip(&segment(FlowKind::Hotfix, None, FlowSource::Topology)),
            "hotfix (inferred from the history)"
        );
        assert_eq!(
            super::flow_tooltip(&segment(FlowKind::Unknown, None, FlowSource::Unknown)),
            "Branch type unknown"
        );
    }

    #[test]
    fn flow_layout_is_stored_in_the_repository() {
        let (repo, _) = classic_snapshot();
        let git = git_core::CliBackend::new(repo.path());
        git_core::flow::write(&git, &git_core::FlowConfig::defaults(&["main"])).unwrap();
        let load = || {
            let backend = git_core::GixBackend::discover(repo.path()).unwrap();
            super::RepoSnapshot::load(&backend).unwrap()
        };
        assert!(!load().flow_layout, "off by default");
        git_core::set_flow_layout(&git, true).unwrap();
        assert!(load().flow_layout);
        git_core::set_flow_layout(&git, false).unwrap();
        assert!(!load().flow_layout);
    }

    #[test]
    fn flow_avoid_crossings_is_stored_in_the_repository() {
        let (repo, _) = classic_snapshot();
        let git = git_core::CliBackend::new(repo.path());
        git_core::flow::write(&git, &git_core::FlowConfig::defaults(&["main"])).unwrap();
        git_core::set_flow_layout(&git, true).unwrap();
        let load = || {
            let backend = git_core::GixBackend::discover(repo.path()).unwrap();
            super::RepoSnapshot::load(&backend).unwrap()
        };
        assert!(load().flow_avoid_crossings, "on while not set");
        git_core::set_flow_avoid_crossings(&git, false).unwrap();
        let off = load();
        assert!(!off.flow_avoid_crossings && off.flow_layout);
        assert_eq!(*off.layout, layout_of(&off, false));
        git_core::set_flow_avoid_crossings(&git, true).unwrap();
        let on = load();
        assert!(on.flow_avoid_crossings);
        assert_eq!(*on.layout, layout_of(&on, true));
    }

    /// Layout of `snapshot`'s history with its Git flow hints.
    fn layout_of(snapshot: &super::RepoSnapshot, avoid_crossings: bool) -> git_graph::Layout {
        let options = git_graph::LayoutOptions {
            wip: snapshot.has_wip.then_some(git_graph::Wip {
                head: snapshot.graph.head,
            }),
            dashed: &snapshot.graph.dashed,
            hints: snapshot
                .flow_hints
                .as_deref()
                .map(|h| git_graph::LaneHints { commits: h }),
            avoid_crossings,
        };
        git_graph::layout_with(&snapshot.graph.commits, &snapshot.graph.order, &options).unwrap()
    }

    #[test]
    fn avoid_crossings_applies_only_to_the_flow_layout() {
        let (_repo, snapshot) = classic_snapshot();
        assert!(snapshot.flow_avoid_crossings, "on by default");
        // Without the Git flow layout only the setting changes.
        let plain = snapshot.with_flow_avoid_crossings(false).unwrap();
        assert!(!plain.flow_avoid_crossings);
        assert_eq!(plain.layout, snapshot.layout);
        // The Git flow layout uses it, also after switching it on later,
        // with a WIP row and with a branch filter.
        let flow = plain.with_flow_layout(true).unwrap();
        assert_eq!(*flow.layout, layout_of(&flow, false));
        let flow = flow.with_flow_avoid_crossings(true).unwrap();
        assert!(flow.flow_avoid_crossings);
        assert_eq!(*flow.layout, layout_of(&flow, true));
        let wip = flow
            .with_flow_avoid_crossings(false)
            .unwrap()
            .with_working_tree(git_core::WorkingTree {
                unstaged: vec![git_core::FileChange {
                    path: "x".into(),
                    kind: git_core::ChangeKind::Modified,
                    old_path: None,
                }],
                staged: Vec::new(),
            })
            .unwrap();
        assert!(wip.has_wip && !wip.flow_avoid_crossings);
        assert_eq!(*wip.layout, layout_of(&wip, false));
        let mut filter = crate::ref_filter::RefFilter::default();
        filter.hidden.insert("refs/heads/develop".to_owned());
        let filtered = wip.with_filter(&filter).unwrap();
        assert!(!filtered.flow_avoid_crossings && filtered.flow_layout);
        assert_eq!(*filtered.layout, layout_of(&filtered, false));
        let whole = filtered
            .with_flow_avoid_crossings(true)
            .unwrap()
            .with_filter(&Default::default())
            .unwrap();
        assert!(whole.flow_avoid_crossings && whole.flow_layout);
        assert_eq!(*whole.layout, layout_of(&whole, true));
    }

    #[test]
    fn flow_layout_groups_lanes_and_survives_status_changes() {
        let (_repo, snapshot) = classic_snapshot();
        let flow = snapshot.with_flow_layout(true).unwrap();
        assert!(flow.flow_layout);
        let lane = |s: &super::RepoSnapshot, summary: &str| {
            let index = s.commits.iter().position(|c| c.summary == summary).unwrap();
            s.layout.node_lane(s.row_of(index)).unwrap()
        };
        assert_eq!(lane(&flow, "v1.0"), 0);
        let develop = lane(&flow, "develop work");
        assert!(lane(&flow, "fix 2.1") < lane(&flow, "bump 2.0"));
        assert!(lane(&flow, "bump 2.0") < develop);
        assert!(lane(&flow, "feature a") > develop);
        // A WIP row appearing keeps the layout; off restores the default.
        let wip = flow
            .with_working_tree(git_core::WorkingTree {
                unstaged: vec![git_core::FileChange {
                    path: "x".into(),
                    kind: git_core::ChangeKind::Modified,
                    old_path: None,
                }],
                staged: Vec::new(),
            })
            .unwrap();
        assert_eq!(lane(&wip, "develop work"), develop);
        let off = flow.with_flow_layout(false).unwrap();
        assert!(!off.flow_layout);
        assert_eq!(off.layout, snapshot.layout);
        // Without Git flow configuration the default layout stays.
        let mut plain = snapshot.clone();
        plain.flow = None;
        assert!(!plain.with_flow_layout(true).unwrap().flow_layout);
    }
}
