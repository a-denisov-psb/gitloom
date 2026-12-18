//! Context menus of commits, branches, tags, remotes, stashes (M3-11) and
//! files (M13-07),
//! built from plain facts so the enable rules are testable.

use crate::actions::ActionId;
use crate::app::{CheckoutTarget, Message};
use crate::icons::Icon;
use crate::overlay::{LabelPart, MenuEntry, MenuShortcut, PillKind};

/// Piece of a menu label (finding #64): text, or a ref name drawn as a
/// pill.
#[derive(Debug, Clone, Copy)]
enum Piece<'a> {
    Text(&'a str),
    Ref(&'a str, PillKind),
}

/// The rich label of `pieces`; the pills get their look from the graph
/// when the app opens the menu (`overlay::resolve_pills`).
fn parts(pieces: &[Piece<'_>]) -> Vec<LabelPart> {
    pieces
        .iter()
        .map(|piece| match *piece {
            Piece::Text(text) => LabelPart::text(text),
            Piece::Ref(name, kind) => LabelPart::pill(name, kind),
        })
        .collect()
}

/// The checked-out branch `head` as a pill; "HEAD" (detached) as the HEAD
/// pill.
fn head_ref(head: &str) -> Piece<'_> {
    if head == "HEAD" {
        Piece::Ref(head, PillKind::Head)
    } else {
        Piece::Ref(head, PillKind::Local)
    }
}

/// `entry` with the label `pieces`.
fn rich(entry: MenuEntry, pieces: &[Piece<'_>]) -> MenuEntry {
    entry.with_parts(parts(pieces))
}

/// Hide/Show and Solo/Unsolo of a branch (M5-08); the checked-out branch
/// cannot be hidden.
fn visibility_entries(
    name: &str,
    kind: git_core::RefKind,
    hidden: bool,
    soloed: bool,
    is_head: bool,
) -> [MenuEntry; 2] {
    let hide = MenuEntry::Item {
        label: if hidden { "Show" } else { "Hide" }.into(),
        shortcut: None,
        enabled: !is_head,
        message: Box::new(Message::ToggleHidden {
            name: name.into(),
            kind,
        }),
        hint: is_head.then(|| "Checked-out branch".to_owned()),
        look: Default::default(),
    };
    let solo = action(
        if soloed { "Unsolo" } else { "Solo" },
        true,
        Message::ToggleSolo {
            name: name.into(),
            kind,
        },
    );
    [hide, solo]
}

/// A write entry (M19-03: every disabled entry says why): disabled
/// without Git (the app adds why), or with `reason` when `possible` is
/// false.
fn gated(label: &str, writable: bool, possible: bool, reason: &str, message: Message) -> MenuEntry {
    if !writable {
        return action(label, false, message);
    }
    item_with_hint(label, (!possible).then_some(reason), message)
}

/// Why the branch's Pull and Unset upstream are disabled.
pub const NO_UPSTREAM: &str = "The branch has no upstream";

fn action(label: &str, enabled: bool, message: Message) -> MenuEntry {
    MenuEntry::Item {
        label: label.into(),
        shortcut: None,
        enabled,
        message: Box::new(message),
        hint: None,
        look: Default::default(),
    }
}

/// History actions on a commit that depend on its position.
#[derive(Debug, Clone, Default)]
pub struct CommitFacts {
    /// A proper ancestor of HEAD and no operation in progress: the commits
    /// after it can be rebased interactively.
    pub rebase_from: bool,
    /// Its message can be edited (HEAD, or linear history up to HEAD).
    pub rewordable: bool,
    /// It can be cherry-picked onto HEAD (not HEAD itself, no operation).
    pub pickable: bool,
    /// It can be reverted (HEAD exists, no operation).
    pub revertable: bool,
    /// HEAD can be reset to it (not HEAD itself, no operation).
    pub resettable: bool,
    /// The operation in progress (e.g. "merge"), which blocks the history
    /// actions; names the reason of the disabled entries (M19-03).
    pub operation: Option<String>,
}

impl CommitFacts {
    /// Why an entry whose fact is false is disabled: the operation in
    /// progress, or `otherwise`.
    fn reason(&self, otherwise: &str) -> String {
        match &self.operation {
            Some(operation) => format!("Not possible while a {operation} is in progress"),
            None => otherwise.to_owned(),
        }
    }
}

/// "Change author…" of the commit menu (M15-11): the commits it changes
/// (the multi-selection or the clicked commit) and why it is disabled.
#[derive(Debug, Clone, Default)]
pub struct AuthorChange {
    pub ids: Vec<String>,
    pub block: Option<String>,
}

/// `head`: checked-out branch name, or "HEAD" when detached; `author`:
/// "Change author…" (`None` for a stash).
pub fn commit(
    id: &str,
    message: &str,
    writable: bool,
    facts: CommitFacts,
    head: &str,
    author: Option<AuthorChange>,
) -> Vec<MenuEntry> {
    let mut entries = commit_menu_entries(id, message, writable, facts, head);
    if let Some(author) = author {
        // After the message entry (M15-11).
        let at = entries
            .iter()
            .position(|e| e.label() == Some("Edit commit message"))
            .map_or(entries.len(), |i| i + 1);
        let enabled = writable && author.block.is_none();
        entries.insert(
            at,
            MenuEntry::Item {
                label: "Change author…".into(),
                shortcut: None,
                enabled,
                hint: author.block.filter(|_| writable),
                message: Box::new(Message::ChangeAuthorStart(author.ids)),
                look: Default::default(),
            },
        );
    }
    entries
}

fn commit_menu_entries(
    id: &str,
    message: &str,
    writable: bool,
    facts: CommitFacts,
    head: &str,
) -> Vec<MenuEntry> {
    vec![
        action(
            "Checkout this commit",
            writable,
            Message::Checkout(CheckoutTarget::Commit(id.into())),
        )
        .with_icon(Icon::Checkout),
        action(
            "Create branch here",
            writable,
            Message::NewBranchStart(Some(id.into())),
        ),
        action(
            "Create tag here",
            writable,
            Message::CreateTagStart(id.into()),
        ),
        MenuEntry::Separator,
        // Without Git (`writable` false) the app names that reason.
        gated(
            "Edit commit message",
            writable,
            facts.rewordable,
            &facts.reason(
                "Only commits of the checked-out branch after its last merge can be edited",
            ),
            Message::RewordStart(id.into()),
        ),
        gated(
            "Interactive rebase from here",
            writable,
            facts.rebase_from,
            &facts.reason("Only commits before the checked-out commit can be rebased"),
            Message::RebasePanelOpened(id.into()),
        )
        .with_icon(Icon::Rebase),
        gated(
            "Cherry-pick commit",
            writable,
            facts.pickable,
            &facts.reason("The commit is the checked-out commit"),
            Message::CherryPick(vec![id.into()]),
        )
        .with_icon(Icon::CherryPick),
        gated(
            "Revert commit",
            writable,
            facts.revertable,
            &facts.reason("There is no checked-out commit"),
            Message::RevertStart(id.into()),
        )
        .with_icon(Icon::Revert),
        reset_entry(
            head,
            gated(
                "",
                writable,
                facts.resettable,
                &facts.reason("There is no checked-out commit"),
                Message::ResetStart(id.into()),
            ),
        ),
        MenuEntry::Separator,
        action("Copy SHA", true, Message::CopyToClipboard(id.into())),
        action(
            "Copy message",
            true,
            Message::CopyToClipboard(message.into()),
        ),
    ]
}

/// Facts about a local branch for its menu.
#[derive(Debug, Clone, Copy)]
pub struct LocalBranch<'a> {
    pub name: &'a str,
    /// Commit the branch points to (for "Create tag here").
    pub target: &'a str,
    pub is_head: bool,
    pub has_upstream: bool,
    pub writable: bool,
    /// Checked-out branch name, or "HEAD" when detached.
    pub head: &'a str,
    /// HEAD can be fast-forwarded to this branch.
    pub head_can_fast_forward: bool,
    /// Hidden / soloed in the graph (M5-08).
    pub hidden: bool,
    pub soloed: bool,
    /// HEAD can be reset to the branch's commit (`CommitFacts::resettable`).
    pub resettable: bool,
}

/// "Reset <head> to this commit…" (finding #64: head as pill, danger).
fn reset_entry(head: &str, entry: MenuEntry) -> MenuEntry {
    rich(
        entry,
        &[
            Piece::Text("Reset "),
            head_ref(head),
            Piece::Text(" to this commit…"),
        ],
    )
    .with_icon(Icon::History)
    .danger()
}

/// "Merge X into Y", "Rebase Y onto X" and, if possible, "Fast-forward Y
/// to X" for the ref of `kind` with full reference name `reference` and
/// display name `name`.
fn merge_entries(
    name: &str,
    kind: PillKind,
    reference: &str,
    head: &str,
    head_can_fast_forward: bool,
    writable: bool,
) -> Vec<MenuEntry> {
    let mut entries = Vec::new();
    let source = Piece::Ref(name, kind);
    if head_can_fast_forward {
        entries.push(
            rich(
                action(
                    "",
                    writable,
                    Message::FastForward {
                        branch: None,
                        source: reference.into(),
                        autostash: false,
                    },
                ),
                &[
                    Piece::Text("Fast-forward "),
                    head_ref(head),
                    Piece::Text(" to "),
                    source,
                ],
            )
            .with_icon(Icon::FastForward),
        );
    }
    entries.push(
        rich(
            action(
                "",
                writable,
                Message::Merge {
                    source: reference.into(),
                    autostash: false,
                },
            ),
            &[
                Piece::Text("Merge "),
                source,
                Piece::Text(" into "),
                head_ref(head),
            ],
        )
        .with_icon(Icon::Merge),
    );
    entries.push(
        rich(
            action(
                "",
                writable,
                Message::Rebase {
                    onto: reference.into(),
                    autostash: false,
                    confirmed: false,
                },
            ),
            &[
                Piece::Text("Rebase "),
                head_ref(head),
                Piece::Text(" onto "),
                source,
            ],
        )
        .with_icon(Icon::Rebase),
    );
    entries
}

/// "Create branch here" at the ref's commit `target`; every ref menu
/// starts its navigation group with it (M13-06, finding #67).
fn create_branch_entry(target: &str, label: &str, writable: bool) -> MenuEntry {
    action(
        "Create branch here",
        writable,
        Message::CreateBranchAtRef {
            target: target.into(),
            label: label.into(),
        },
    )
}

/// "Reset <head> to this commit…" at the ref's commit `target`; first
/// entry of the destructive group of every ref menu (finding #67).
fn ref_reset_entry(target: &str, head: &str, writable: bool, resettable: bool) -> MenuEntry {
    reset_entry(
        head,
        action(
            "",
            writable && resettable,
            Message::ResetStart(target.into()),
        ),
    )
}

/// Local branch menu (M13-06; navigation first since finding #67).
pub fn local_branch(branch: LocalBranch<'_>) -> Vec<MenuEntry> {
    let LocalBranch {
        name,
        target,
        is_head,
        has_upstream,
        writable,
        head,
        head_can_fast_forward,
        hidden,
        soloed,
        resettable,
    } = branch;
    let (pull, push) = if is_head {
        (Message::Pull(None), Message::Push { force: false })
    } else {
        (
            Message::PullBranch(name.into()),
            Message::PushBranch(name.into()),
        )
    };
    // Navigation first (finding #67, ADR-067); like GitKraken no Checkout
    // for the checked-out branch.
    let mut entries = Vec::new();
    let branch = Piece::Ref(name, PillKind::Local);
    if !is_head {
        entries.push(
            rich(
                action(
                    "",
                    writable,
                    Message::Checkout(CheckoutTarget::Local(name.into())),
                ),
                &[Piece::Text("Checkout "), branch],
            )
            .with_icon(Icon::Checkout),
        );
    }
    entries.extend([
        create_branch_entry(target, name, writable),
        MenuEntry::Separator,
        gated("Pull", writable, has_upstream, NO_UPSTREAM, pull),
        action("Push", writable, push),
        action(
            "Set upstream…",
            writable,
            Message::SetUpstreamStart(name.into()),
        ),
        gated(
            "Unset upstream",
            writable,
            has_upstream,
            NO_UPSTREAM,
            Message::UnsetUpstream(name.into()),
        ),
    ]);
    // Merging the checked-out branch into itself makes no sense.
    if !is_head {
        entries.push(MenuEntry::Separator);
        entries.extend(merge_entries(
            name,
            PillKind::Local,
            &format!("refs/heads/{name}"),
            head,
            head_can_fast_forward,
            writable,
        ));
    }
    entries.extend([
        MenuEntry::Separator,
        ref_reset_entry(target, head, writable, resettable),
        rich(
            action("", writable, Message::RenameStart(name.into())),
            &[Piece::Text("Rename "), branch, Piece::Text("…")],
        ),
        // The checked-out branch cannot be deleted.
        rich(
            MenuEntry::Item {
                label: String::new(),
                shortcut: None,
                enabled: writable && !is_head,
                message: Box::new(Message::DeleteBranch(name.into())),
                hint: is_head.then(|| "Checked-out branch".to_owned()),
                look: Default::default(),
            },
            &[Piece::Text("Delete "), branch],
        )
        .with_icon(Icon::Trash)
        .danger(),
        MenuEntry::Separator,
        action(
            "Copy branch name",
            true,
            Message::CopyToClipboard(name.into()),
        ),
        action(
            "Copy commit sha",
            true,
            Message::CopyToClipboard(target.into()),
        ),
        MenuEntry::Separator,
    ]);
    entries.extend(visibility_entries(
        name,
        git_core::RefKind::LocalBranch,
        hidden,
        soloed,
        is_head,
    ));
    entries.extend([
        MenuEntry::Separator,
        action(
            "Create tag here",
            writable,
            Message::CreateTagStart(target.into()),
        ),
    ]);
    entries
}

/// Facts about a remote branch for its menu.
#[derive(Debug, Clone, Copy)]
pub struct RemoteBranch<'a> {
    /// Short name (`origin/topic`).
    pub name: &'a str,
    /// Commit the branch points to.
    pub target: &'a str,
    pub writable: bool,
    /// Checked-out branch name, or "HEAD" when detached.
    pub head: &'a str,
    /// HEAD can be fast-forwarded to this branch.
    pub head_can_fast_forward: bool,
    /// Local branch tracking this one that is not checked out and can be
    /// fast-forwarded to it.
    pub behind_local: Option<&'a str>,
    pub hidden: bool,
    pub soloed: bool,
    /// HEAD can be reset to the branch's commit.
    pub resettable: bool,
}

/// Remote branch menu (M13-06; navigation first since finding #67).
pub fn remote_branch(branch: RemoteBranch<'_>) -> Vec<MenuEntry> {
    let RemoteBranch {
        name,
        target,
        writable,
        head,
        head_can_fast_forward,
        behind_local,
        hidden,
        soloed,
        resettable,
    } = branch;
    let reference = format!("refs/remotes/{name}");
    let branch = Piece::Ref(name, PillKind::Remote);
    // Navigation first, then fast-forward, merge and rebase (finding #67,
    // ADR-067).
    let mut entries = vec![
        rich(
            action(
                "",
                writable,
                Message::Checkout(CheckoutTarget::Remote(name.into())),
            ),
            &[Piece::Text("Checkout "), branch],
        )
        .with_icon(Icon::Checkout),
        create_branch_entry(target, name, writable),
        MenuEntry::Separator,
    ];
    if let Some(local) = behind_local {
        entries.push(
            rich(
                action(
                    "",
                    writable,
                    Message::FastForward {
                        branch: Some(local.into()),
                        source: reference.clone(),
                        autostash: false,
                    },
                ),
                &[
                    Piece::Text("Fast-forward "),
                    Piece::Ref(local, PillKind::Local),
                    Piece::Text(" to "),
                    branch,
                ],
            )
            .with_icon(Icon::FastForward),
        );
    }
    entries.extend(merge_entries(
        name,
        PillKind::Remote,
        &reference,
        head,
        head_can_fast_forward,
        writable,
    ));
    entries.extend([
        MenuEntry::Separator,
        ref_reset_entry(target, head, writable, resettable),
        rich(
            action("", writable, Message::DeleteRemoteBranch(name.into())),
            &[Piece::Text("Delete "), branch],
        )
        .with_icon(Icon::Trash)
        .danger(),
        MenuEntry::Separator,
        action(
            "Copy branch name",
            true,
            Message::CopyToClipboard(name.into()),
        ),
        action(
            "Copy commit sha",
            true,
            Message::CopyToClipboard(target.into()),
        ),
        MenuEntry::Separator,
    ]);
    entries.extend(visibility_entries(
        name,
        git_core::RefKind::RemoteBranch,
        hidden,
        soloed,
        false,
    ));
    entries.extend([
        MenuEntry::Separator,
        action(
            "Create tag here",
            writable,
            Message::CreateTagStart(target.into()),
        ),
    ]);
    entries
}

/// Facts about a branch dropped onto another one (M4-11).
#[derive(Debug, Clone, Copy)]
pub struct DropFacts<'a> {
    /// Dragged branch (short name) and whether it is a remote branch.
    pub source: &'a str,
    pub source_remote: bool,
    /// Branch it was dropped on.
    pub target: &'a str,
    pub target_remote: bool,
    /// Commit the target points to (base of an interactive rebase onto it).
    pub target_commit: &'a str,
    /// Checked-out branch, if any.
    pub head: Option<&'a str>,
    /// The target is a local branch that is a proper ancestor of the source.
    pub can_fast_forward: bool,
    /// Writing is possible and no operation is in progress.
    pub writable: bool,
}

fn needs_checkout(label: &[Piece<'_>], enabled: bool, branch: &str, message: Message) -> MenuEntry {
    if enabled {
        return rich(action("", true, message), label);
    }
    rich(
        MenuEntry::Item {
            label: String::new(),
            shortcut: None,
            enabled: false,
            message: Box::new(message),
            hint: Some(format!("Check out {branch} first")),
            look: Default::default(),
        },
        label,
    )
}

/// Menu after dropping branch S onto branch T (planning decision M4):
/// fast-forward T to S (if possible), merge S into T, rebase S onto T,
/// interactive rebase S onto T. Items that need another checked-out branch
/// are disabled with "Check out <branch> first".
pub fn drop_menu(facts: DropFacts<'_>) -> Vec<MenuEntry> {
    let DropFacts {
        source,
        source_remote,
        target,
        target_remote,
        target_commit,
        head,
        can_fast_forward,
        writable,
    } = facts;
    let reference = |name: &str, remote: bool| {
        if remote {
            format!("refs/remotes/{name}")
        } else {
            format!("refs/heads/{name}")
        }
    };
    let source_ref = reference(source, source_remote);
    let target_checked_out = !target_remote && head == Some(target);
    let source_checked_out = !source_remote && head == Some(source);
    let pill = |name, remote| {
        Piece::Ref(
            name,
            if remote {
                PillKind::Remote
            } else {
                PillKind::Local
            },
        )
    };
    let (source_pill, target_pill) = (pill(source, source_remote), pill(target, target_remote));
    let mut entries = Vec::new();
    if can_fast_forward && !target_remote {
        entries.push(
            rich(
                action(
                    "",
                    writable,
                    Message::FastForward {
                        branch: (!target_checked_out).then(|| target.to_owned()),
                        source: source_ref.clone(),
                        autostash: false,
                    },
                ),
                &[
                    Piece::Text("Fast-forward "),
                    target_pill,
                    Piece::Text(" to "),
                    source_pill,
                ],
            )
            .with_icon(Icon::FastForward),
        );
    }
    entries.push(
        needs_checkout(
            &[
                Piece::Text("Merge "),
                source_pill,
                Piece::Text(" into "),
                target_pill,
            ],
            writable && target_checked_out,
            target,
            Message::Merge {
                source: source_ref,
                autostash: false,
            },
        )
        .with_icon(Icon::Merge),
    );
    entries.push(
        needs_checkout(
            &[
                Piece::Text("Rebase "),
                source_pill,
                Piece::Text(" onto "),
                target_pill,
            ],
            writable && source_checked_out,
            source,
            Message::Rebase {
                onto: reference(target, target_remote),
                autostash: false,
                confirmed: false,
            },
        )
        .with_icon(Icon::Rebase),
    );
    entries.push(
        needs_checkout(
            &[
                Piece::Text("Interactive rebase "),
                source_pill,
                Piece::Text(" onto "),
                target_pill,
            ],
            writable && source_checked_out,
            source,
            Message::RebasePanelOpened(target_commit.to_owned()),
        )
        .with_icon(Icon::Rebase),
    );
    entries
}

/// Facts about a tag for its menu (M13-06).
#[derive(Debug, Clone, Copy)]
pub struct Tag<'a> {
    pub name: &'a str,
    /// The tag's commit (annotated tags peeled).
    pub target: &'a str,
    pub writable: bool,
    /// Checked-out branch name, or "HEAD" when detached.
    pub head: &'a str,
    pub head_can_fast_forward: bool,
    pub resettable: bool,
    /// The only remote, named in the push and delete labels.
    pub remote: Option<&'a str>,
}

/// Tag menu (M13-06; navigation first since finding #67).
pub fn tag(tag: Tag<'_>) -> Vec<MenuEntry> {
    let Tag {
        name,
        target,
        writable,
        head,
        head_can_fast_forward,
        resettable,
        remote,
    } = tag;
    let pill = Piece::Ref(name, PillKind::Tag);
    // The remote is no ref: plain text.
    let (push_to, delete_from) = match remote {
        Some(remote) => (format!(" to {remote}"), format!(" from {remote}")),
        None => ("…".to_owned(), " from remote…".to_owned()),
    };
    // Navigation first (finding #67, ADR-067); a tag has no Checkout.
    let mut entries = vec![
        create_branch_entry(target, name, writable),
        MenuEntry::Separator,
        rich(
            action("", writable, Message::PushTag(name.into())),
            &[Piece::Text("Push "), pill, Piece::Text(&push_to)],
        ),
        MenuEntry::Separator,
    ];
    entries.extend(merge_entries(
        name,
        PillKind::Tag,
        &format!("refs/tags/{name}"),
        head,
        head_can_fast_forward,
        writable,
    ));
    entries.extend([
        MenuEntry::Separator,
        ref_reset_entry(target, head, writable, resettable),
        rich(
            action("", writable, Message::DeleteTag(name.into())),
            &[Piece::Text("Delete "), pill, Piece::Text(" locally")],
        )
        .with_icon(Icon::Trash)
        .danger(),
        rich(
            action("", writable, Message::DeleteRemoteTag(name.into())),
            &[Piece::Text("Delete "), pill, Piece::Text(&delete_from)],
        )
        .with_icon(Icon::Trash)
        .danger(),
        MenuEntry::Separator,
        action("Copy tag name", true, Message::CopyToClipboard(name.into())),
        action(
            "Copy commit sha",
            true,
            Message::CopyToClipboard(target.into()),
        ),
    ]);
    entries
}

/// `any_shown` / `any_hidden`: some of the remote's branches are shown /
/// hidden in the graph.
/// Facts for the remote menu.
#[derive(Debug, Clone)]
pub struct RemoteFacts {
    pub writable: bool,
    pub any_shown: bool,
    pub any_hidden: bool,
    /// Defined outside the repository config: `git remote` cannot change it.
    pub external: Option<git_core::ConfigScope>,
    pub has_url: bool,
    /// The remote's website (M12-03), if its URL has one.
    pub website: Option<String>,
}

pub fn remote(name: &str, facts: &RemoteFacts) -> Vec<MenuEntry> {
    let RemoteFacts {
        writable,
        any_shown,
        any_hidden,
        external,
        has_url,
        ref website,
    } = facts;
    let (writable, any_shown, any_hidden, external, has_url) =
        (*writable, *any_shown, *any_hidden, *external, *has_url);
    // Outside the repository config: only Fetch (if it has a URL).
    let config_entry = |label: &str, message: Message| match external {
        Some(scope) => MenuEntry::Item {
            label: label.into(),
            shortcut: None,
            enabled: false,
            message: Box::new(message),
            hint: Some(scope.hint().into()),
            look: Default::default(),
        },
        None => action(label, writable, message),
    };
    let mut entries = vec![action(
        "Fetch",
        writable && (external.is_none() || has_url),
        Message::FetchRemote(name.into()),
    )];
    if let Some(url) = website {
        entries.push(MenuEntry::item(
            git_core::remote_web::web_label(url),
            Message::OpenLink(url.clone()),
        ));
    }
    entries.extend([
        MenuEntry::Separator,
        config_entry("Edit URL…", Message::EditRemoteUrl(name.into())),
        config_entry("Rename…", Message::RenameRemoteStart(name.into())),
        config_entry("Remove", Message::RemoveRemote(name.into()))
            .with_icon(Icon::Trash)
            .danger(),
        MenuEntry::Separator,
        action(
            "Hide all",
            any_shown,
            Message::HideRemote {
                remote: name.into(),
                hide: true,
            },
        ),
        action(
            "Show all",
            any_hidden,
            Message::HideRemote {
                remote: name.into(),
                hide: false,
            },
        ),
    ]);
    entries
}

/// `restorable`: apply/pop are allowed (no merge or rebase in progress).
pub fn stash(id: &str, writable: bool, restorable: bool) -> Vec<MenuEntry> {
    vec![
        action(
            "Apply stash",
            writable && restorable,
            Message::StashApply(id.into()),
        )
        .with_icon(Icon::Pop),
        action(
            "Pop stash",
            writable && restorable,
            Message::StashPop(id.into()),
        )
        .with_icon(Icon::Pop),
        action(
            "Rename stash…",
            writable,
            Message::RenameStashStart(id.into()),
        ),
        MenuEntry::Separator,
        action("Delete stash", writable, Message::StashDrop(id.into()))
            .with_icon(Icon::Trash)
            .danger(),
    ]
}

/// Context menu on one of several selected left panel rows (M12-11):
/// delete them all; hide or show the branches among them.
pub fn bulk(
    plan: &crate::ref_selection::BulkPlan,
    branches: bool,
    all_hidden: bool,
    writable: bool,
) -> Vec<MenuEntry> {
    let mut entries = vec![action(
        &plan.menu_label(),
        writable && !plan.is_empty(),
        Message::BulkDeleteStart,
    )
    .with_icon(Icon::Trash)
    .danger()];
    if branches {
        entries.push(MenuEntry::Separator);
        entries.push(if all_hidden {
            MenuEntry::item("Show in graph", Message::HideSelected(false))
        } else {
            MenuEntry::item("Hide in graph", Message::HideSelected(true))
        });
    }
    entries
}

/// Context menu of a submodule row (M12-06).
pub fn submodule(path: &str, writable: bool) -> Vec<MenuEntry> {
    vec![
        action(
            "Update",
            writable,
            Message::SubmoduleUpdate(Some(path.into())),
        ),
        MenuEntry::item("Open in new tab", Message::OpenSubmodule(path.into())),
        MenuEntry::item(
            "Open in file manager",
            Message::OpenFileLocation(path.into()),
        ),
        MenuEntry::Separator,
        MenuEntry::item("Copy path", Message::CopyToClipboard(path.into())),
    ]
}

/// Context menu of the SUBMODULES header (M12-06).
pub fn submodules_header(enabled: bool) -> Vec<MenuEntry> {
    vec![action(
        "Update all submodules",
        enabled,
        Message::SubmoduleUpdate(None),
    )]
}

/// Hint of the diff tool entry when Preferences has none set.
pub const NO_DIFF_TOOL: &str = "Set a diff tool in Preferences → External tools";

/// Facts about a file row for its menu (M13-07).
#[derive(Debug, Clone)]
pub struct FileFacts<'a> {
    pub file: &'a git_core::FileChange,
    pub area: crate::app::FileArea,
    pub writable: bool,
    /// Commit of a file in the commit details (history and blame start there).
    pub commit: Option<&'a str>,
    /// First parent of `commit` (`None`: root commit).
    pub parent: Option<&'a str>,
    /// The stash part the file is listed in, for a file of a stash
    /// (finding #55); `None` otherwise.
    pub stash: Option<git_core::StashPart>,
    /// A diff tool is chosen in Preferences (or Git's configured one).
    pub diff_tool: bool,
    /// "Open in external editor" (built by the app from its settings).
    pub editor: MenuEntry,
    /// Absolute path with native separators for "Copy file path".
    pub copy_path: String,
}

/// Why the external diff tool cannot open a diff of `kind` (finding #57):
/// only an untracked file of the working tree has no previous version.
pub const UNTRACKED_DIFF: &str = "Not available for untracked files";

/// What `git difftool` compares for a diff of `kind`, with the sides the
/// internal diff shows (finding #57); `first_parent` is the first parent of
/// a commit (`None`: root commit). Shared by the diff header button, Ctrl+D
/// and the file menus.
pub fn external_diff_target(
    kind: &git_core::DiffKind,
    first_parent: Option<String>,
) -> Result<git_core::DiffTarget, &'static str> {
    use git_core::{DiffKind, DiffTarget};
    match kind {
        DiffKind::Commit(id) => Ok(DiffTarget::Commit {
            id: id.clone(),
            parent: first_parent,
        }),
        DiffKind::Unstaged => Ok(DiffTarget::Unstaged),
        DiffKind::Staged => Ok(DiffTarget::Staged),
        DiffKind::Stash { id, part } => Ok(DiffTarget::Stash {
            id: id.clone(),
            part: *part,
        }),
        DiffKind::Untracked => Err(UNTRACKED_DIFF),
    }
}

/// The diff a file row shows, as the panel builds it (`None`: a commit
/// file without one selected commit).
pub fn row_diff_kind(
    file: &git_core::FileChange,
    area: crate::app::FileArea,
    commit: Option<&str>,
    stash: Option<git_core::StashPart>,
) -> Option<git_core::DiffKind> {
    use crate::app::FileArea;
    use git_core::DiffKind;
    Some(match area {
        FileArea::Unstaged if file.kind == git_core::ChangeKind::Untracked => DiffKind::Untracked,
        FileArea::Unstaged => DiffKind::Unstaged,
        FileArea::Staged => DiffKind::Staged,
        FileArea::Commit => {
            let id = commit?.to_owned();
            match stash {
                Some(part) => DiffKind::Stash { id, part },
                None => DiffKind::Commit(id),
            }
        }
    })
}

fn item_with_hint(label: &str, reason: Option<&str>, message: Message) -> MenuEntry {
    MenuEntry::Item {
        label: label.into(),
        shortcut: None,
        enabled: reason.is_none(),
        message: Box::new(message),
        hint: reason.map(str::to_owned),
        look: Default::default(),
    }
}

/// File menus like GitKraken's (M13-07): unstaged, staged and commit files.
/// Stage, unstage, discard, history, blame, the external tools and the
/// file location have the icons these actions have elsewhere in the app
/// (ADR-064); copy and ignore entries have none.
pub fn file(facts: FileFacts<'_>) -> Vec<MenuEntry> {
    use crate::app::{DiscardTarget, FileArea};
    use git_core::ChangeKind;
    let FileFacts {
        file,
        area,
        writable,
        commit,
        parent,
        stash,
        diff_tool,
        editor,
        copy_path,
    } = facts;
    let path = file.path.clone();
    // A shown shortcut comes from the action registry; it runs the entry
    // while the menu is open (finding #64, update 26).
    let write = |label: &str, shortcut: Option<ActionId>, message: Message| MenuEntry::Item {
        label: label.into(),
        shortcut: shortcut.and_then(MenuShortcut::action),
        enabled: writable,
        message: Box::new(message),
        hint: None,
        look: Default::default(),
    };
    let mut entries = Vec::new();
    match area {
        FileArea::Unstaged => entries.extend([
            write(
                "Stage",
                Some(ActionId::StageSelected),
                Message::Stage(file.clone()),
            )
            .with_icon(Icon::Plus),
            write(
                "Discard changes",
                None,
                Message::Discard(DiscardTarget::File(file.clone())),
            )
            .with_icon(Icon::Trash)
            .danger(),
            write("Ignore", None, Message::IgnoreFile(path.clone())),
            MenuEntry::Separator,
        ]),
        FileArea::Staged => entries.extend([
            write(
                "Unstage",
                Some(ActionId::UnstageSelected),
                Message::Unstage(file.clone()),
            )
            .with_icon(Icon::Minus),
            write(
                "Discard changes",
                None,
                Message::Discard(DiscardTarget::Staged(file.clone())),
            )
            .with_icon(Icon::Trash)
            .danger(),
            action(
                "Copy commit message prompt…",
                true,
                Message::CopyPromptRequested,
            ),
            MenuEntry::Separator,
        ]),
        FileArea::Commit => {}
    }
    if file.kind == ChangeKind::Conflicted {
        entries.push(write(
            "Open in merge tool",
            None,
            Message::OpenMergeTool(path.clone()),
        ));
    }
    let untracked = file.kind == ChangeKind::Untracked;
    let untracked_hint = untracked.then_some("Untracked files have no history");
    // History of the file (M5-09); from a commit it starts there.
    entries.push(
        item_with_hint(
            "File history",
            untracked_hint,
            Message::FileHistoryOpened {
                path: path.clone(),
                start: commit.map(str::to_owned),
            },
        )
        .with_icon(Icon::History),
    );
    // Blame (M5-10): the working copy, or the file at the commit; a file
    // deleted there is blamed at the parent, where it still exists.
    let (blame_reason, blame_rev) = match (area, file.kind) {
        (_, ChangeKind::Untracked) => (untracked_hint, None),
        (FileArea::Commit, ChangeKind::Added) => (Some("Added in this commit"), None),
        (FileArea::Commit, ChangeKind::Deleted) => match parent {
            Some(parent) => (None, Some(parent.to_owned())),
            None => (Some("Deleted in this commit"), None),
        },
        (FileArea::Commit, _) => (None, commit.map(str::to_owned)),
        (_, ChangeKind::Added) => (Some("Not committed yet"), None),
        // Deleted in the working copy: blame the committed version.
        (_, ChangeKind::Deleted) => (None, Some("HEAD".to_owned())),
        _ => (None, None),
    };
    entries.push(
        item_with_hint(
            "File blame",
            blame_reason,
            Message::FileBlameOpened {
                path: path.clone(),
                start: commit.map(str::to_owned),
                rev: blame_rev,
            },
        )
        .with_icon(Icon::Blame),
    );
    entries.push(MenuEntry::Separator);
    // External diff tool (M5/M8): the sides of the diff the row shows,
    // like the diff header button (finding #57).
    let target = match row_diff_kind(file, area, commit, stash) {
        Some(kind) => external_diff_target(&kind, parent.map(str::to_owned)),
        None => Err("Select one commit"),
    };
    let diff_reason = if !diff_tool {
        Some(NO_DIFF_TOOL)
    } else if file.kind == ChangeKind::Conflicted {
        Some("Use the merge tool for conflicts")
    } else {
        target.as_ref().err().copied()
    };
    entries.push(
        item_with_hint(
            "Open in external diff tool",
            diff_reason,
            Message::ExternalDiffFile {
                // Disabled without a target; the message is never sent then.
                target: target.unwrap_or(git_core::DiffTarget::Unstaged),
                path: path.clone(),
                old_path: file.old_path.clone(),
            },
        )
        .with_icon(Icon::ExternalTool),
    );
    entries.push(editor);
    // Checked when the entry runs (no file I/O on the UI thread): a file
    // that is not in the working tree shows its nearest folder with a
    // notice (M19-02).
    entries.push(
        item_with_hint("Open file location", None, Message::OpenFileLocation(path))
            .with_icon(Icon::FolderOpen),
    );
    entries.extend([
        MenuEntry::Separator,
        action("Copy file path", true, Message::CopyToClipboard(copy_path)),
    ]);
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Labels of enabled items, and of disabled items with their hint.
    fn summary(menu: &[MenuEntry]) -> (Vec<&str>, Vec<(&str, Option<&str>)>) {
        let mut enabled = Vec::new();
        let mut disabled = Vec::new();
        for entry in menu {
            if let MenuEntry::Item {
                label,
                enabled: on,
                hint,
                ..
            } = entry
            {
                if *on {
                    enabled.push(label.as_str());
                } else {
                    disabled.push((label.as_str(), hint.as_deref()));
                }
            }
        }
        (enabled, disabled)
    }

    fn branch(is_head: bool, has_upstream: bool) -> Vec<MenuEntry> {
        local_branch(LocalBranch {
            name: "topic",
            target: "c1",
            is_head,
            has_upstream,
            writable: true,
            head: "main",
            head_can_fast_forward: false,
            hidden: false,
            soloed: false,
            resettable: true,
        })
    }

    fn remote_menu(behind_local: Option<&str>, head_can_fast_forward: bool) -> Vec<MenuEntry> {
        remote_branch(RemoteBranch {
            name: "origin/topic",
            target: "r1",
            writable: true,
            head: "main",
            head_can_fast_forward,
            behind_local,
            hidden: false,
            soloed: false,
            resettable: true,
        })
    }

    fn message_of(menu: &[MenuEntry], label: &str) -> Option<Message> {
        menu.iter().find_map(|e| match e {
            MenuEntry::Item {
                label: l, message, ..
            } if l == label => Some(message.as_ref().clone()),
            _ => None,
        })
    }

    #[test]
    fn other_branches_merge_into_head() {
        let menu = branch(false, false);
        assert!(matches!(
            message_of(&menu, "Merge topic into main"),
            Some(Message::Merge { source, autostash: false }) if source == "refs/heads/topic"
        ));
        assert!(message_of(&menu, "Fast-forward main to topic").is_none());
        assert!(matches!(
            message_of(&menu, "Rebase main onto topic"),
            Some(Message::Rebase { onto, autostash: false, .. }) if onto == "refs/heads/topic"
        ));
        // The checked-out branch offers no merge.
        let head = branch(true, false);
        assert!(!summary(&head).0.iter().any(|l| l.starts_with("Merge")));

        let ahead = local_branch(LocalBranch {
            name: "topic",
            target: "c1",
            is_head: false,
            has_upstream: false,
            writable: true,
            head: "main",
            head_can_fast_forward: true,
            hidden: false,
            soloed: false,
            resettable: true,
        });
        assert!(matches!(
            message_of(&ahead, "Fast-forward main to topic"),
            Some(Message::FastForward { branch: None, source, .. }) if source == "refs/heads/topic"
        ));
    }

    #[test]
    fn remote_branch_merges_and_fast_forwards() {
        let menu = remote_menu(None, false);
        assert!(matches!(
            message_of(&menu, "Merge origin/topic into main"),
            Some(Message::Merge { source, .. }) if source == "refs/remotes/origin/topic"
        ));
        assert!(!summary(&menu)
            .0
            .iter()
            .any(|l| l.starts_with("Fast-forward")));

        let menu = remote_menu(Some("topic"), true);
        assert!(matches!(
            message_of(&menu, "Fast-forward topic to origin/topic"),
            Some(Message::FastForward { branch: Some(b), source, .. })
                if b == "topic" && source == "refs/remotes/origin/topic"
        ));
        assert!(message_of(&menu, "Fast-forward main to origin/topic").is_some());
    }

    /// All labels with "---" for separators.
    fn layout(menu: &[MenuEntry]) -> Vec<&str> {
        menu.iter()
            .map(|e| match e {
                MenuEntry::Item { label, .. } => label.as_str(),
                MenuEntry::Separator => "---",
                _ => "?",
            })
            .collect()
    }

    fn tag_menu(remote: Option<&'static str>, writable: bool, resettable: bool) -> Vec<MenuEntry> {
        tag(Tag {
            name: "v1",
            target: "t1",
            writable,
            head: "main",
            head_can_fast_forward: true,
            resettable,
            remote,
        })
    }

    #[test]
    fn local_branch_menu_order() {
        assert_eq!(
            layout(&branch(false, true)),
            [
                "Checkout topic",
                "Create branch here",
                "---",
                "Pull",
                "Push",
                "Set upstream…",
                "Unset upstream",
                "---",
                "Merge topic into main",
                "Rebase main onto topic",
                "---",
                "Reset main to this commit…",
                "Rename topic…",
                "Delete topic",
                "---",
                "Copy branch name",
                "Copy commit sha",
                "---",
                "Hide",
                "Solo",
                "---",
                "Create tag here",
            ]
        );
        let menu = branch(false, true);
        assert!(matches!(
            message_of(&menu, "Create branch here"),
            Some(Message::CreateBranchAtRef { target, label }) if target == "c1" && label == "topic"
        ));
        assert!(matches!(
            message_of(&menu, "Reset main to this commit…"),
            Some(Message::ResetStart(id)) if id == "c1"
        ));
        assert!(matches!(
            message_of(&menu, "Copy commit sha"),
            Some(Message::CopyToClipboard(id)) if id == "c1"
        ));
        assert!(matches!(
            message_of(&menu, "Copy branch name"),
            Some(Message::CopyToClipboard(name)) if name == "topic"
        ));
    }

    #[test]
    fn checked_out_branch_cannot_be_checked_out_or_deleted() {
        let head = branch(true, true);
        // Like GitKraken: no Checkout entry at all for the checked-out branch.
        assert!(!layout(&head).iter().any(|l| l.starts_with("Checkout")));
        assert_eq!(layout(&head)[..3], ["Create branch here", "---", "Pull"]);
        assert_eq!(hint_of(&head, "Delete topic"), Some("Checked-out branch"));
        let other = branch(false, true);
        let (enabled, _) = summary(&other);
        assert!(enabled.contains(&"Checkout topic") && enabled.contains(&"Delete topic"));
    }

    #[test]
    fn remote_branch_menu_order() {
        assert_eq!(
            layout(&remote_menu(Some("topic"), true)),
            [
                "Checkout origin/topic",
                "Create branch here",
                "---",
                "Fast-forward topic to origin/topic",
                "Fast-forward main to origin/topic",
                "Merge origin/topic into main",
                "Rebase main onto origin/topic",
                "---",
                "Reset main to this commit…",
                "Delete origin/topic",
                "---",
                "Copy branch name",
                "Copy commit sha",
                "---",
                "Hide",
                "Solo",
                "---",
                "Create tag here",
            ]
        );
        let menu = remote_menu(None, false);
        assert!(matches!(
            message_of(&menu, "Create branch here"),
            Some(Message::CreateBranchAtRef { target, .. }) if target == "r1"
        ));
        assert!(matches!(
            message_of(&menu, "Delete origin/topic"),
            Some(Message::DeleteRemoteBranch(name)) if name == "origin/topic"
        ));
    }

    #[test]
    fn tag_menu_order() {
        assert_eq!(
            layout(&tag_menu(Some("origin"), true, true)),
            [
                "Create branch here",
                "---",
                "Push v1 to origin",
                "---",
                "Fast-forward main to v1",
                "Merge v1 into main",
                "Rebase main onto v1",
                "---",
                "Reset main to this commit…",
                "Delete v1 locally",
                "Delete v1 from origin",
                "---",
                "Copy tag name",
                "Copy commit sha",
            ]
        );
        // Merge entries use the tag ref; git peels it to the commit.
        let menu = tag_menu(None, true, true);
        assert!(matches!(
            message_of(&menu, "Merge v1 into main"),
            Some(Message::Merge { source, .. }) if source == "refs/tags/v1"
        ));
        // Without exactly one remote the push and delete ask for one.
        assert!(matches!(
            message_of(&menu, "Push v1…"),
            Some(Message::PushTag(t)) if t == "v1"
        ));
        assert!(message_of(&menu, "Delete v1 from remote…").is_some());
        // Create branch here and Copy commit sha use the peeled commit.
        assert!(matches!(
            message_of(&menu, "Create branch here"),
            Some(Message::CreateBranchAtRef { target, label }) if target == "t1" && label == "v1"
        ));
        assert!(matches!(
            message_of(&menu, "Copy commit sha"),
            Some(Message::CopyToClipboard(id)) if id == "t1"
        ));
    }

    /// Finding #67 (ADR-067): in every ref menu Checkout (if any) and
    /// "Create branch here" come before the first fast-forward, merge or
    /// rebase entry, "Create branch here" right after Checkout or first.
    #[test]
    fn ref_menus_navigate_before_they_integrate() {
        let integrates = |l: &&str| {
            l.starts_with("Fast-forward") || l.starts_with("Merge") || l.starts_with("Rebase")
        };
        let menus = [
            ("local", branch(false, true)),
            ("checked-out", branch(true, true)),
            ("remote", remote_menu(Some("topic"), true)),
            ("remote, no fast-forward", remote_menu(None, false)),
            ("tag", tag_menu(Some("origin"), true, true)),
            ("tag, read-only", tag_menu(None, false, false)),
        ];
        for (what, menu) in &menus {
            let labels = layout(menu);
            let create = labels
                .iter()
                .position(|l| *l == "Create branch here")
                .unwrap_or_else(|| panic!("{what}: no Create branch here"));
            match labels.iter().position(|l| l.starts_with("Checkout")) {
                Some(checkout) => {
                    assert_eq!(checkout, 0, "{what}: Checkout first");
                    assert_eq!(create, 1, "{what}: Create branch here after Checkout");
                }
                None => assert_eq!(create, 0, "{what}: Create branch here first"),
            }
            assert_eq!(
                labels[create + 1],
                "---",
                "{what}: separator after the group"
            );
            if let Some(first) = labels.iter().position(integrates) {
                assert!(create < first, "{what}: navigation before integration");
            }
        }
        // The checked-out branch keeps its missing Checkout (like GitKraken).
        assert!(!layout(&menus[1].1)
            .iter()
            .any(|l| l.starts_with("Checkout")));
    }

    #[test]
    fn reset_from_a_ref_follows_the_commit_facts() {
        let menu = tag_menu(None, true, false);
        let (enabled, disabled) = summary(&menu);
        assert!(enabled.contains(&"Create branch here"));
        assert!(disabled
            .iter()
            .any(|(l, _)| *l == "Reset main to this commit…"));
        let mut facts = LocalBranch {
            name: "topic",
            target: "c1",
            is_head: false,
            has_upstream: false,
            writable: true,
            head: "main",
            head_can_fast_forward: false,
            hidden: false,
            soloed: false,
            resettable: false,
        };
        assert!(summary(&local_branch(facts))
            .1
            .iter()
            .any(|(l, _)| *l == "Reset main to this commit…"));
        facts.resettable = true;
        assert!(summary(&local_branch(facts))
            .0
            .contains(&"Reset main to this commit…"));
    }

    #[test]
    fn pull_and_unset_need_an_upstream() {
        let plain = branch(false, false);
        let (enabled, _) = summary(&plain);
        assert!(!enabled.contains(&"Pull") && !enabled.contains(&"Unset upstream"));
        assert!(enabled.contains(&"Push") && enabled.contains(&"Set upstream…"));
        let tracking = branch(false, true);
        let (enabled, _) = summary(&tracking);
        assert!(enabled.contains(&"Pull") && enabled.contains(&"Unset upstream"));
    }

    #[test]
    fn head_branch_pulls_and_pushes_like_the_toolbar() {
        let menu = branch(true, true);
        let message = |label: &str| {
            menu.iter().find_map(|e| match e {
                MenuEntry::Item {
                    label: l, message, ..
                } if l == label => Some(message.as_ref().clone()),
                _ => None,
            })
        };
        assert!(matches!(message("Pull"), Some(Message::Pull(None))));
        assert!(matches!(
            message("Push"),
            Some(Message::Push { force: false })
        ));
        let other = branch(false, true);
        assert!(other.iter().any(|e| matches!(e, MenuEntry::Item { message, .. } if matches!(message.as_ref(), Message::PullBranch(b) if b == "topic"))));
    }

    #[test]
    fn commit_menu_history_actions_follow_the_facts() {
        let none = commit("c1", "msg", true, CommitFacts::default(), "main", None);
        let (enabled, _) = summary(&none);
        assert_eq!(
            enabled,
            [
                "Checkout this commit",
                "Create branch here",
                "Create tag here",
                "Copy SHA",
                "Copy message"
            ]
        );
        let all = CommitFacts {
            rebase_from: true,
            rewordable: true,
            pickable: true,
            revertable: true,
            resettable: true,
            operation: None,
        };
        let menu = commit("c1", "msg", true, all.clone(), "topic", None);
        let (_, disabled) = summary(&menu);
        assert!(disabled.is_empty(), "{disabled:?}");
        assert!(matches!(
            message_of(&commit("c1", "msg", true, all, "topic", None), "Reset topic to this commit…"),
            Some(Message::ResetStart(id)) if id == "c1"
        ));
    }

    /// M15-11: "Change author…" follows the message entry, for all
    /// selected commits; disabled with the reason of the first blocked one.
    #[test]
    fn commit_menu_change_author() {
        let ids = vec!["c1".to_owned(), "c3".to_owned()];
        let menu = commit(
            "c1",
            "msg",
            true,
            CommitFacts::default(),
            "main",
            Some(AuthorChange {
                ids: ids.clone(),
                block: None,
            }),
        );
        let labels: Vec<&str> = menu
            .iter()
            .filter_map(|e| match e {
                MenuEntry::Item { label, .. } => Some(label.as_str()),
                _ => None,
            })
            .collect();
        let at = labels.iter().position(|l| *l == "Change author…").unwrap();
        assert_eq!(labels[at - 1], "Edit commit message");
        assert!(matches!(
            message_of(&menu, "Change author…"),
            Some(Message::ChangeAuthorStart(i)) if i == ids
        ));
        let blocked = commit(
            "c1",
            "msg",
            true,
            CommitFacts::default(),
            "main",
            Some(AuthorChange {
                ids,
                block: Some("c3c3c3c: Check out a branch that contains this commit".into()),
            }),
        );
        assert_eq!(
            hint_of(&blocked, "Change author…"),
            Some("c3c3c3c: Check out a branch that contains this commit")
        );
        // Stashes: no entry.
        let stash = commit("s", "msg", true, CommitFacts::default(), "main", None);
        assert!(message_of(&stash, "Change author…").is_none());
    }

    fn drop_facts<'a>(head: Option<&'a str>, can_fast_forward: bool) -> DropFacts<'a> {
        DropFacts {
            source: "feature",
            source_remote: false,
            target: "main",
            target_remote: false,
            target_commit: "c0",
            head,
            can_fast_forward,
            writable: true,
        }
    }

    fn hint_of<'a>(menu: &'a [MenuEntry], label: &str) -> Option<&'a str> {
        menu.iter().find_map(|e| match e {
            MenuEntry::Item { label: l, hint, .. } if l == label => hint.as_deref(),
            _ => None,
        })
    }

    #[test]
    fn drop_onto_the_checked_out_target_merges() {
        let menu = drop_menu(drop_facts(Some("main"), true));
        let (enabled, disabled) = summary(&menu);
        assert_eq!(
            enabled,
            ["Fast-forward main to feature", "Merge feature into main"]
        );
        assert_eq!(
            hint_of(&menu, "Rebase feature onto main"),
            Some("Check out feature first")
        );
        assert_eq!(disabled.len(), 2);
        assert!(matches!(
            message_of(&menu, "Fast-forward main to feature"),
            Some(Message::FastForward { branch: None, source, .. }) if source == "refs/heads/feature"
        ));
    }

    #[test]
    fn drop_with_the_source_checked_out_rebases() {
        let menu = drop_menu(drop_facts(Some("feature"), false));
        let (enabled, _) = summary(&menu);
        assert_eq!(
            enabled,
            [
                "Rebase feature onto main",
                "Interactive rebase feature onto main"
            ]
        );
        assert_eq!(
            hint_of(&menu, "Merge feature into main"),
            Some("Check out main first")
        );
        assert!(matches!(
            message_of(&menu, "Interactive rebase feature onto main"),
            Some(Message::RebasePanelOpened(base)) if base == "c0"
        ));
    }

    #[test]
    fn fast_forward_of_a_branch_that_is_not_checked_out() {
        let menu = drop_menu(drop_facts(Some("other"), true));
        let (enabled, _) = summary(&menu);
        assert_eq!(enabled, ["Fast-forward main to feature"]);
        assert!(matches!(
            message_of(&menu, "Fast-forward main to feature"),
            Some(Message::FastForward { branch: Some(b), .. }) if b == "main"
        ));
        // Remote targets cannot be fast-forwarded or merged into.
        let mut facts = drop_facts(Some("feature"), true);
        facts.target = "origin/main";
        facts.target_remote = true;
        let menu = drop_menu(facts);
        assert!(message_of(&menu, "Fast-forward origin/main to feature").is_none());
        assert!(matches!(
            message_of(&menu, "Rebase feature onto origin/main"),
            Some(Message::Rebase { onto, .. }) if onto == "refs/remotes/origin/main"
        ));
    }

    #[test]
    fn read_only_keeps_only_copy_actions() {
        let menu = local_branch(LocalBranch {
            name: "topic",
            target: "c1",
            is_head: false,
            has_upstream: true,
            writable: false,
            head: "main",
            head_can_fast_forward: true,
            hidden: false,
            soloed: false,
            resettable: true,
        });
        // Hiding only changes the view, not the repository.
        assert_eq!(
            summary(&menu).0,
            ["Copy branch name", "Copy commit sha", "Hide", "Solo"]
        );
        assert_eq!(
            summary(&commit(
                "c1",
                "msg",
                false,
                CommitFacts {
                    rebase_from: true,
                    rewordable: true,
                    pickable: true,
                    revertable: true,
                    resettable: true,
                    operation: None,
                },
                "main",
                None
            ))
            .0,
            ["Copy SHA", "Copy message"]
        );
        assert_eq!(
            summary(&tag_menu(Some("origin"), false, true)).0,
            ["Copy tag name", "Copy commit sha"]
        );
        let remote_read_only = remote_branch(RemoteBranch {
            name: "origin/topic",
            target: "r1",
            writable: false,
            head: "main",
            head_can_fast_forward: true,
            behind_local: Some("topic"),
            hidden: false,
            soloed: false,
            resettable: true,
        });
        assert_eq!(
            summary(&remote_read_only).0,
            ["Copy branch name", "Copy commit sha", "Hide", "Solo"]
        );
        let read_only = RemoteFacts {
            any_shown: false,
            ..facts(false, None)
        };
        assert!(summary(&remote("origin", &read_only)).0.is_empty());
    }

    #[test]
    fn hide_and_solo_entries() {
        let head = branch(true, false);
        assert_eq!(hint_of(&head, "Hide"), Some("Checked-out branch"));
        assert!(summary(&head).0.contains(&"Solo"));
        let hidden = local_branch(LocalBranch {
            name: "topic",
            target: "c1",
            is_head: false,
            has_upstream: false,
            writable: true,
            head: "main",
            head_can_fast_forward: false,
            hidden: true,
            soloed: true,
            resettable: true,
        });
        assert!(matches!(
            message_of(&hidden, "Show"),
            Some(Message::ToggleHidden { name, .. }) if name == "topic"
        ));
        assert!(message_of(&hidden, "Unsolo").is_some());
        assert!(message_of(&remote_menu(None, false), "Hide").is_some());

        let menu = remote("origin", &facts(true, None));
        let (enabled, disabled) = summary(&menu);
        assert!(enabled.contains(&"Hide all"));
        assert!(disabled.iter().any(|(l, _)| *l == "Show all"));
    }

    fn change(kind: git_core::ChangeKind) -> git_core::FileChange {
        git_core::FileChange {
            path: "src/a.rs".into(),
            kind,
            old_path: None,
        }
    }

    fn file_menu(
        change: &git_core::FileChange,
        area: crate::app::FileArea,
        writable: bool,
        diff_tool: bool,
    ) -> Vec<MenuEntry> {
        let commit = (area == crate::app::FileArea::Commit).then_some("c2");
        super::file(FileFacts {
            file: change,
            area,
            writable,
            commit,
            parent: commit.map(|_| "c1"),
            stash: None,
            diff_tool,
            editor: action("Open in external editor", true, Message::OpenInEditor(None)),
            copy_path: "/repo/src/a.rs".into(),
        })
    }

    #[test]
    fn file_menus_are_ordered_like_gitkraken() {
        use crate::app::FileArea;
        use git_core::ChangeKind;
        let modified = change(ChangeKind::Modified);
        let tail = [
            "---",
            "Open in external diff tool",
            "Open in external editor",
            "Open file location",
            "---",
            "Copy file path",
        ];
        let with_tail = |head: &[&'static str]| -> Vec<&'static str> {
            head.iter().copied().chain(tail).collect()
        };
        assert_eq!(
            layout(&file_menu(&modified, FileArea::Unstaged, true, true)),
            with_tail(&[
                "Stage",
                "Discard changes",
                "Ignore",
                "---",
                "File history",
                "File blame",
            ])
        );
        assert_eq!(
            layout(&file_menu(&modified, FileArea::Staged, true, true)),
            with_tail(&[
                "Unstage",
                "Discard changes",
                "Copy commit message prompt…",
                "---",
                "File history",
                "File blame",
            ])
        );
        assert_eq!(
            layout(&file_menu(&modified, FileArea::Commit, true, true)),
            with_tail(&["File history", "File blame"])
        );
        // Conflicted files add the merge tool before the history.
        let conflicted = change(ChangeKind::Conflicted);
        assert_eq!(
            layout(&file_menu(&conflicted, FileArea::Unstaged, true, true))[4..7],
            ["Open in merge tool", "File history", "File blame"]
        );
        let menu = file_menu(&conflicted, FileArea::Unstaged, true, true);
        assert_eq!(
            hint_of(&menu, "Open in external diff tool"),
            Some("Use the merge tool for conflicts")
        );
    }

    #[test]
    fn file_menu_messages() {
        use crate::app::{DiscardTarget, FileArea};
        use git_core::{ChangeKind, DiffTarget};
        let modified = change(ChangeKind::Modified);
        let staged = file_menu(&modified, FileArea::Staged, true, true);
        assert!(matches!(
            message_of(&staged, "Discard changes"),
            Some(Message::Discard(DiscardTarget::Staged(f))) if f.path == "src/a.rs"
        ));
        assert!(matches!(
            message_of(&staged, "Open in external diff tool"),
            Some(Message::ExternalDiffFile {
                target: DiffTarget::Staged,
                ..
            })
        ));
        assert!(matches!(
            message_of(&staged, "File blame"),
            Some(Message::FileBlameOpened {
                start: None,
                rev: None,
                ..
            })
        ));
        // Commit files: parent against commit, blame and history at the commit.
        let commit = file_menu(&modified, FileArea::Commit, true, true);
        assert!(matches!(
            message_of(&commit, "Open in external diff tool"),
            Some(Message::ExternalDiffFile {
                target: DiffTarget::Commit { id, parent: Some(p) },
                ..
            }) if id == "c2" && p == "c1"
        ));
        assert!(matches!(
            message_of(&commit, "File blame"),
            Some(Message::FileBlameOpened { start: Some(s), rev: Some(r), .. })
                if s == "c2" && r == "c2"
        ));
        assert!(matches!(
            message_of(&commit, "Copy file path"),
            Some(Message::CopyToClipboard(p)) if p == "/repo/src/a.rs"
        ));
        // Deleted in the commit: blame at the parent, not in the worktree.
        let deleted_file = change(ChangeKind::Deleted);
        let deleted = file_menu(&deleted_file, FileArea::Commit, true, true);
        assert!(matches!(
            message_of(&deleted, "File blame"),
            Some(Message::FileBlameOpened { rev: Some(r), .. }) if r == "c1"
        ));
        // Not in the working tree: still enabled, the nearest folder opens
        // with a notice (M19-02).
        assert_eq!(hint_of(&deleted, "Open file location"), None);
        // Deleted in the working copy: blame the committed version.
        let gone = file_menu(&deleted_file, FileArea::Unstaged, true, true);
        assert!(matches!(
            message_of(&gone, "File blame"),
            Some(Message::FileBlameOpened { rev: Some(r), .. }) if r == "HEAD"
        ));
    }

    #[test]
    fn file_menu_enable_rules() {
        use crate::app::FileArea;
        use git_core::ChangeKind;
        let untracked_file = change(ChangeKind::Untracked);
        let untracked = file_menu(&untracked_file, FileArea::Unstaged, true, true);
        for label in ["File history", "File blame"] {
            assert_eq!(
                hint_of(&untracked, label),
                Some("Untracked files have no history")
            );
        }
        assert!(hint_of(&untracked, "Open in external diff tool").is_some());
        let added_file = change(ChangeKind::Added);
        let added = file_menu(&added_file, FileArea::Commit, true, true);
        assert_eq!(hint_of(&added, "File blame"), Some("Added in this commit"));
        assert!(summary(&added).0.contains(&"File history"));
        // No diff tool chosen.
        let modified = change(ChangeKind::Modified);
        let menu = file_menu(&modified, FileArea::Unstaged, true, false);
        assert_eq!(
            hint_of(&menu, "Open in external diff tool"),
            Some(NO_DIFF_TOOL)
        );
        // Read-only: only the write entries are disabled.
        for area in [FileArea::Unstaged, FileArea::Staged] {
            let menu = file_menu(&modified, area, false, true);
            let (enabled, disabled) = summary(&menu);
            let disabled: Vec<_> = disabled.iter().map(|(l, _)| *l).collect();
            assert!(disabled.contains(&"Discard changes"), "{area:?}");
            assert!(enabled.contains(&"File blame") && enabled.contains(&"Copy file path"));
            assert!(enabled.contains(&"Open in external diff tool"));
        }
    }

    /// Finding #57: for every kind of diff, the diff header button (which
    /// uses [`external_diff_target`]) is enabled exactly when "Open in
    /// external diff tool" of the file row with that kind is, and both
    /// carry the same target.
    #[test]
    fn external_diff_button_and_file_menu_agree() {
        use crate::app::FileArea;
        use git_core::{ChangeKind, DiffKind, DiffTarget, StashPart};
        let stash = |part| DiffKind::Stash {
            id: "s1".into(),
            part,
        };
        let kinds = [
            DiffKind::Commit("c2".into()),
            DiffKind::Staged,
            DiffKind::Unstaged,
            DiffKind::Untracked,
            stash(StashPart::Staged),
            stash(StashPart::Unstaged),
            stash(StashPart::Untracked),
        ];
        for kind in kinds {
            // The file row the panel shows for this kind (ui/panel.rs).
            let (change_kind, area, commit, part) = match &kind {
                DiffKind::Commit(id) => (ChangeKind::Modified, FileArea::Commit, Some(id), None),
                DiffKind::Staged => (ChangeKind::Modified, FileArea::Staged, None, None),
                DiffKind::Unstaged => (ChangeKind::Modified, FileArea::Unstaged, None, None),
                DiffKind::Untracked => (ChangeKind::Untracked, FileArea::Unstaged, None, None),
                DiffKind::Stash { id, part } => {
                    let change = if *part == StashPart::Untracked {
                        ChangeKind::Untracked
                    } else {
                        ChangeKind::Modified
                    };
                    (change, FileArea::Commit, Some(id), Some(*part))
                }
            };
            let file = change(change_kind);
            assert_eq!(
                row_diff_kind(&file, area, commit.map(String::as_str), part).as_ref(),
                Some(&kind)
            );
            let menu = super::file(FileFacts {
                file: &file,
                area,
                writable: true,
                commit: commit.map(String::as_str),
                parent: commit.map(|_| "c1"),
                stash: part,
                diff_tool: true,
                editor: MenuEntry::Separator,
                copy_path: String::new(),
            });
            let button = external_diff_target(&kind, Some("c1".into()));
            let entry = hint_of(&menu, "Open in external diff tool");
            assert_eq!(button.is_ok(), entry.is_none(), "{kind:?}");
            if let Ok(target) = button {
                assert!(
                    matches!(
                        message_of(&menu, "Open in external diff tool"),
                        Some(Message::ExternalDiffFile { target: t, .. }) if t == target
                    ),
                    "{kind:?}"
                );
            } else {
                assert_eq!(entry, Some(UNTRACKED_DIFF));
            }
        }
        // The stash parts carry the internal diff's sides.
        assert_eq!(
            external_diff_target(&stash(StashPart::Untracked), None),
            Ok(DiffTarget::Stash {
                id: "s1".into(),
                part: StashPart::Untracked
            })
        );
    }

    fn facts(writable: bool, external: Option<git_core::ConfigScope>) -> RemoteFacts {
        RemoteFacts {
            writable,
            any_shown: true,
            any_hidden: false,
            external,
            has_url: true,
            website: None,
        }
    }

    #[test]
    fn remote_outside_the_repository_config_can_only_be_fetched() {
        let hint = "Defined in the global Git configuration";
        let menu = remote("glob", &facts(true, Some(git_core::ConfigScope::Global)));
        let (enabled, _) = summary(&menu);
        assert!(enabled.contains(&"Fetch"));
        for label in ["Edit URL…", "Rename…", "Remove"] {
            assert!(!enabled.contains(&label), "{label}");
            assert_eq!(hint_of(&menu, label), Some(hint));
        }
        // Without a URL there is nothing to fetch from.
        let no_url = RemoteFacts {
            has_url: false,
            ..facts(true, Some(git_core::ConfigScope::Global))
        };
        assert!(!summary(&remote("glob", &no_url)).0.contains(&"Fetch"));
        // Repository remotes keep every entry.
        let menu = remote("origin", &facts(true, None));
        let (enabled, _) = summary(&menu);
        for label in ["Fetch", "Edit URL…", "Rename…", "Remove"] {
            assert!(enabled.contains(&label), "{label}");
        }
    }

    #[test]
    fn stash_restore_is_blocked_during_operations() {
        assert_eq!(
            summary(&stash("s", true, false)).0,
            ["Rename stash…", "Delete stash"]
        );
        assert_eq!(
            summary(&stash("s", true, true)).0,
            ["Apply stash", "Pop stash", "Rename stash…", "Delete stash"]
        );
    }

    /// Label, icon and tone of every item (finding #64).
    fn looks(menu: &[MenuEntry]) -> Vec<(String, Option<Icon>, crate::overlay::Tone)> {
        menu.iter()
            .filter_map(|e| {
                let look = e.look()?;
                Some((e.label()?.to_owned(), look.icon, look.tone))
            })
            .collect()
    }

    /// Ref pills of item `label` as (name, kind).
    fn pills(menu: &[MenuEntry], label: &str) -> Vec<(String, PillKind)> {
        menu.iter()
            .find(|e| e.label() == Some(label))
            .and_then(MenuEntry::look)
            .map(|look| {
                look.parts
                    .iter()
                    .filter_map(|p| match p {
                        LabelPart::Ref(r) => Some((r.name.clone(), r.kind)),
                        LabelPart::Text(_) => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn dropped<'a>(source_remote: bool, head: Option<&'a str>) -> DropFacts<'a> {
        DropFacts {
            source: if source_remote {
                "origin/topic"
            } else {
                "topic"
            },
            source_remote,
            target: "main",
            target_remote: false,
            target_commit: "c0",
            head,
            can_fast_forward: true,
            writable: true,
        }
    }

    fn tag_of(remote: Option<&str>) -> Vec<MenuEntry> {
        tag(Tag {
            name: "v1.0",
            target: "t1",
            writable: true,
            head: "main",
            head_can_fast_forward: true,
            resettable: true,
            remote,
        })
    }

    /// Finding #64 (ADR-064): only the main and the dangerous actions have
    /// an icon (in the file menus too, update 26); reset, delete, drop
    /// stash and discard are in the danger tone. Every menu is checked
    /// entry by entry.
    #[test]
    fn icons_and_tones_per_action() {
        use crate::overlay::Tone::{Danger, Normal};
        use git_core::ChangeKind;
        let ahead = local_branch(LocalBranch {
            name: "topic",
            target: "c1",
            is_head: false,
            has_upstream: true,
            writable: true,
            head: "main",
            head_can_fast_forward: true,
            hidden: false,
            soloed: false,
            resettable: true,
        });
        let commit_menu = commit(
            "c1",
            "msg",
            true,
            CommitFacts::default(),
            "main",
            Some(AuthorChange::default()),
        );
        let plan = crate::ref_selection::BulkPlan::new(
            &[(git_core::RefKind::LocalBranch, "a".into())],
            Some("main"),
            &[],
        );
        let menus: Vec<(&str, Vec<MenuEntry>)> = vec![
            ("commit", commit_menu),
            ("local", ahead),
            ("head", branch(true, true)),
            ("remote", remote_menu(Some("topic"), true)),
            ("drop", drop_menu(dropped(false, Some("main")))),
            ("drop remote", drop_menu(dropped(true, Some("topic")))),
            ("tag", tag_of(Some("origin"))),
            ("tag remotes", tag_of(None)),
            ("remote", remote("origin", &facts(true, None))),
            ("stash", stash("s", true, true)),
            ("bulk", bulk(&plan, true, false, true)),
        ];
        let expected = |label: &str| -> (Option<Icon>, crate::overlay::Tone) {
            let starts = |prefix: &str| label.starts_with(prefix);
            if starts("Checkout ") {
                (Some(Icon::Checkout), Normal)
            } else if starts("Merge ") {
                (Some(Icon::Merge), Normal)
            } else if starts("Rebase ") || starts("Interactive rebase ") {
                (Some(Icon::Rebase), Normal)
            } else if starts("Fast-forward ") {
                (Some(Icon::FastForward), Normal)
            } else if starts("Cherry-pick ") {
                (Some(Icon::CherryPick), Normal)
            } else if starts("Revert ") {
                (Some(Icon::Revert), Normal)
            } else if starts("Reset ") {
                (Some(Icon::History), Danger)
            } else if starts("Delete ") || label == "Remove" {
                (Some(Icon::Trash), Danger)
            } else if label == "Apply stash" || label == "Pop stash" {
                (Some(Icon::Pop), Normal)
            } else {
                (None, Normal)
            }
        };
        let mut seen = Vec::new();
        for (name, menu) in &menus {
            for (label, icon, tone) in looks(menu) {
                assert_eq!((icon, tone), expected(&label), "{name}: {label}");
                seen.push(label);
            }
        }
        for label in [
            "Checkout this commit",
            "Checkout topic",
            "Checkout origin/topic",
            "Merge topic into main",
            "Rebase main onto topic",
            "Interactive rebase from here",
            "Interactive rebase topic onto main",
            "Fast-forward main to topic",
            "Fast-forward topic to origin/topic",
            "Cherry-pick commit",
            "Revert commit",
            "Reset main to this commit…",
            "Delete topic",
            "Delete origin/topic",
            "Delete v1.0 locally",
            "Delete v1.0 from origin",
            "Delete v1.0 from remote…",
            "Remove",
            "Apply stash",
            "Pop stash",
            "Delete stash",
            "Edit commit message",
            "Change author…",
            "Copy SHA",
            "Push v1.0 to origin",
        ] {
            assert!(seen.iter().any(|l| l == label), "missing {label}");
        }

        // File menus (update 26): the icons these actions have elsewhere
        // in the app; discard in the danger tone; copy and ignore without.
        // The editor entry comes from the app (`app::editor_entry`).
        let file_look = |label: &str| -> (Option<Icon>, crate::overlay::Tone) {
            match label {
                "Stage" => (Some(Icon::Plus), Normal),
                "Unstage" => (Some(Icon::Minus), Normal),
                "Discard changes" => (Some(Icon::Trash), Danger),
                "Open in external diff tool" => (Some(Icon::ExternalTool), Normal),
                "File blame" => (Some(Icon::Blame), Normal),
                "File history" => (Some(Icon::History), Normal),
                "Open file location" => (Some(Icon::FolderOpen), Normal),
                _ => (None, Normal),
            }
        };
        for area in [
            crate::app::FileArea::Unstaged,
            crate::app::FileArea::Staged,
            crate::app::FileArea::Commit,
        ] {
            for kind in [ChangeKind::Modified, ChangeKind::Conflicted] {
                let menu = file_menu(&change(kind), area, true, true);
                for (label, icon, tone) in looks(&menu) {
                    assert_eq!(
                        (icon, tone),
                        file_look(&label),
                        "{area:?} {kind:?}: {label}"
                    );
                }
            }
        }
        // Submodule and header menus get no pills and no icons.
        let plain = [submodule("lib", true), submodules_header(true)];
        for menu in plain.iter() {
            for entry in menu {
                if let Some(look) = entry.look() {
                    assert!(look.parts.is_empty() && look.icon.is_none(), "{entry:?}");
                }
            }
        }
    }

    /// Finding #64: ref names in labels are pills of their kind; the
    /// detached HEAD is the HEAD pill; remote names are plain text.
    #[test]
    fn ref_names_in_labels_are_pills() {
        use PillKind::{Head, Local, Remote, Tag as TagPill};
        let p = |name: &str, kind| (name.to_owned(), kind);
        let local = branch(false, true);
        assert_eq!(
            pills(&local, "Merge topic into main"),
            [p("topic", Local), p("main", Local)]
        );
        assert_eq!(
            pills(&local, "Rebase main onto topic"),
            [p("main", Local), p("topic", Local)]
        );
        assert_eq!(pills(&local, "Checkout topic"), [p("topic", Local)]);
        assert_eq!(pills(&local, "Rename topic…"), [p("topic", Local)]);
        assert_eq!(pills(&local, "Delete topic"), [p("topic", Local)]);
        assert_eq!(
            pills(&local, "Reset main to this commit…"),
            [p("main", Local)]
        );
        assert!(pills(&local, "Copy branch name").is_empty());
        assert!(pills(&local, "Pull").is_empty());

        let remote = remote_menu(Some("topic"), true);
        assert_eq!(
            pills(&remote, "Fast-forward topic to origin/topic"),
            [p("topic", Local), p("origin/topic", Remote)]
        );
        assert_eq!(
            pills(&remote, "Fast-forward main to origin/topic"),
            [p("main", Local), p("origin/topic", Remote)]
        );
        assert_eq!(
            pills(&remote, "Delete origin/topic"),
            [p("origin/topic", Remote)]
        );

        let dropped = drop_menu(dropped(true, Some("main")));
        assert_eq!(
            pills(&dropped, "Merge origin/topic into main"),
            [p("origin/topic", Remote), p("main", Local)]
        );
        assert_eq!(
            pills(&dropped, "Interactive rebase origin/topic onto main"),
            [p("origin/topic", Remote), p("main", Local)]
        );

        let tags = tag_of(Some("origin"));
        assert_eq!(pills(&tags, "Push v1.0 to origin"), [p("v1.0", TagPill)]);
        assert_eq!(
            pills(&tags, "Delete v1.0 from origin"),
            [p("v1.0", TagPill)]
        );
        assert_eq!(
            pills(&tags, "Merge v1.0 into main"),
            [p("v1.0", TagPill), p("main", Local)]
        );

        let detached = commit("c1", "msg", true, CommitFacts::default(), "HEAD", None);
        assert_eq!(
            pills(&detached, "Reset HEAD to this commit…"),
            [p("HEAD", Head)]
        );
        assert!(pills(&detached, "Cherry-pick commit").is_empty());
    }
}
