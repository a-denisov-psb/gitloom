# Roadmap

## Current milestone

**Final check and release 1.0.0 (M6-13, M6-15; ADR-042)** → [`milestones/M6-release-readiness.md`](milestones/M6-release-readiness.md): the maintainer runs `docs/RELEASE-CHECKLIST.md` (sections 1 … 8, including 7 … 7zd); 1.0.0 is released from `develop` when the maintainer asks.

Single release line (ADR-042): everything from M7 on ships with **1.0.0**. Milestones end without a release; Claude Code continues with the next planned milestone. 1.0.0 (M6-15) is released from `develop` after M20 and the maintainer's full run of `docs/RELEASE-CHECKLIST.md`, only when the maintainer asks.

## Vision

A fast, native, open-source Git client that GitKraken users can use without relearning anything: same layout, same interactions, same shortcuts. Leaner than current GitKraken: no accounts, no cloud, no AI, no integrations, no subscription.

Safe to use for beginners: every local action can be undone and lands exactly in the state before (ADR-043), and no situation leaves the user without a visible way back (ADR-044).

## Milestones

| ID | Version | Name | Status |
|---|---|---|---|
| M0 | 0.1.0 | Layout shell | Done |
| M1 | 0.2.0 | Real repository (read-only) and lane graph | Done |
| M2 | 0.3.0 | Working copy: stage, commit, stash | Done |
| M3 | 0.4.0 | Branches and remotes | Done |
| M4 | 0.5.0 | Merge, rebase, conflicts, undo | Done |
| M5 | 0.6.0 | Productivity parity | Done |
| M6 | 1.0.0 | Release readiness | Done except M6-10 (SignPath), M6-13 (checklist run) and M6-15 (release) |
| M7 | 1.0.0 | Left panel tree, diff view modes and Git flow | Done |
| M8 | 1.0.0 | Repository settings and tools | Done |
| M9 | 1.0.0 | Fixes and consistency | Done |
| M10 | 1.0.0 | Clone, init and Git settings | Done |
| M11 | 1.0.0 | Graph columns, themes and syntax highlighting | Done |
| M12 | 1.0.0 | Workflow polish | Done |
| M13 | 1.0.0 | Git flow graph layout | Done |
| M14 | 1.0.0 | Commit details like GitKraken | Done |
| M15 | 1.0.0 | Polish before 1.0.0 | Done |
| M16 | 1.0.0 | Theme system | Done |
| M17 | 1.0.0 | Theme editor | Done |
| M18 | 1.0.0 | Theme revision | Done |
| M19 | 1.0.0 | History files and visible failures | Done |
| M20 | 1.0.0 | Tool list instead of presets | Done |

The planning chat details the next milestones ahead of time so that Claude Code never waits (ADR-042).

### M0 – Layout shell (done)

iced shell with tabs, toolbar, sidebar, graph table, staging and detail panel, diff placeholder, status bar. Sample data only.

### M1 – Real repository (read-only) and lane graph (done)

Open any local non-bare repository and see real history with a correct lane graph, refs, working tree status, commit details and read-only diffs. Session restore. No demo data left in the app.

### M2 – Working copy (done)

The daily loop without a terminal: file watcher, stage/unstage and discard by file, hunk and line, commit and amend, stash with stashes in the graph, undo/redo for commit, amend and discard. All writes go through the new `CliBackend`. Context menu and modal infrastructure moved here from M3. Details: [`milestones/M2-working-copy.md`](milestones/M2-working-copy.md).

### M3 – Branches and remotes (done)

Checkout (local, remote → tracking branch, detached HEAD), create/rename/delete branches and tags, fetch (manual and automatic), pull with mode selection, push with upstream setup and force-with-lease, upstream and remote management, context menus on commits, branches, tags and remotes, undo/redo for ref operations. Network operations show progress, can be cancelled and use Gitloom as askpass helper; credentials are never stored. Details: [`milestones/M3-branches-remotes.md`](milestones/M3-branches-remotes.md).

### M4 – Merge, rebase, conflicts (done)

Merge and fast-forward, rebase and interactive rebase (pick, reword, squash, fixup, drop, reorder), cherry-pick (one or many), revert, reset soft/mixed/hard, a conflict resolution view (ours, theirs, editable output), continue/skip/abort for running operations, drag and drop of branches, multi-selection in the graph and undo/redo for all of them. Gitloom acts as Git's editor, so no command waits for a terminal. Details: [`milestones/M4-merge-rebase.md`](milestones/M4-merge-rebase.md).

### M5 – Productivity parity (done)

Action registry with shortcut list (Ctrl+/), settings view, light and dark theme, zoom and fullscreen, SVG icon set, command palette, commit search, hide and solo branches, file history and blame, opt-in avatars, external diff/merge tools, open in terminal and file manager. Details: [`milestones/M5-productivity.md`](milestones/M5-productivity.md).

### M6 – Release readiness (1.0)

Product identity in one place (name "Gitloom" kept, ADR-033), license GPL-3.0-or-later with third-party notices and About dialog, app icon, crash reports (local only), opt-in update check, accessibility pass, packaging (AppImage, tar.gz, universal dmg, msi/zip for Windows x64 and x86) and a tag-driven release workflow, Windows signing via SignPath Foundation, macOS ad-hoc signature, public repository with release candidates rc.1 … rc.4, user documentation, a consolidated Windows walkthrough and the open GitKraken checks. Open: M6-10 (SignPath), M6-13 (checklist run, now the final check before 1.0.0) and M6-15 (1.0.0, after M14). Details: [`milestones/M6-release-readiness.md`](milestones/M6-release-readiness.md).

### M7 – Left panel tree, diff view modes and Git flow (done)

Branch folders, icons, highlighted checked-out branch and hidden-branch counter in the left panel like GitKraken; Hunk, Inline and Split diff views with staging in every mode; GitKraken's Git flow: initialize per repository (git-flow compatible config), GITFLOW section in the left panel, start and finish of features, releases and hotfixes with conflict resume and undo. Ships with 1.0.0 (ADR-042). Details: [`milestones/M7-diff-modes-gitflow.md`](milestones/M7-diff-modes-gitflow.md).

### M8 – Repository settings and tools (done)

Preferences group "Repository · <name>" (Identity, SSH key, Gitflow); identities with a default kept in the global Git config; "Committing as …" in the commit panel; SSH key per repository via `core.sshCommand`; external editor for the repository and single files. Ships with 1.0.0 (ADR-042). Details: [`milestones/M8-repository-settings.md`](milestones/M8-repository-settings.md).

### M9 – Fixes and consistency (done)

Stash pop/apply that stops in conflicts becomes a normal conflict with a banner, "Drop stash" and Undo back to the exact state before; discard and reset work while files are conflicted; reset on the HEAD commit; sharp icons at fractional zoom; left panel order and GITFLOW content like GitKraken; character counter inside the summary field. Details: [`milestones/M9-fixes-and-consistency.md`](milestones/M9-fixes-and-consistency.md).

### M10 – Clone, init and Git settings (done)

- Start screen like GitKraken's New Tab: Open a repo, Clone a repo, Start a local repo; recent repositories with name and path; Customize (Preferences, Manage identities); Resources (user guide, report an issue; links open the browser). No hosted-repo creation, no boards.
- Clone: URL, parent folder, name, full path preview, progress and cancel, askpass, submodules recursive; opens in a tab.
- Init ("Start a local repo"): name, folder, default branch name (`init.defaultBranch`, Preferences → General), optional README and `.gitignore`; opens in a tab.
- Commit signing (GPG and SSH): Preferences → Signing with key choice, format, GPG program, "Sign commits/tags by default" (Git config); signature status in the commit details. No key generator.
- Preferences → Repository → Commit: commit template (prefills summary and description, respects and writes `commit.template`, "Remove comments") and the message prompt template. "Copy commit message prompt…" (staged area context menu, palette): modal with preview, size, truncation note and Copy; content: instruction, commit template, branch, last 5–10 summaries, file list with +/−, staged diff with a size limit. No AI inside Gitloom.
- Small options: auto-prune on fetch, delete `.orig` files after merging (`mergetool.keepBackup`), `core.longpaths` (Windows), toolbar labels on/off.

Details: [`milestones/M10-clone-init-settings.md`](milestones/M10-clone-init-settings.md).

### M11 – Graph columns, themes and syntax highlighting (done)

- Graph columns: drag column borders, double click for optimal width, column menu (gear in the header) to show/hide branch/tag, graph, message, author, date, SHA; replaces the automatic hiding of columns.
- Style tokens in the palette (header band); the extra theme built here was removed again (ADR-054): Dark and Light only.
- Stash node like GitKraken: dashed square with a stash icon in its own lane right of the base commit, dotted connector; an empty stash message shows as "WIP on <branch>" (graph and STASHES section).
- Syntax highlighting in diffs, blame, file history and the conflict view: syntect with the `two-face` syntax set; whole old/new files highlighted in the background and mapped to diff lines, cached per blob, size limit, colors per theme.
- Preferences → Editor like GitKraken: font, font size, tab size, line numbers, word wrap, syntax highlighting on/off.

Details: [`milestones/M11-graph-themes-highlighting.md`](milestones/M11-graph-themes-highlighting.md).

### M12 – Workflow polish (done)

- File lists: a click on the selected file deselects it (the diff closes); hover shows only Stage/Unstage, per-file Discard moves to the context menu (deviation, maintainer decision 2026-11-10).
- Remotes: "Open on GitHub/GitLab/Bitbucket" (other hosts "Open in browser") in the remote context menu and the palette; repository start page only, URL derived offline.
- Conflict view and running operations like GitKraken: "conflict n of N" with arrows, side headers "Commit <sha> on <branch>", a graph row and a details header for the conflict state, Conflicted/Resolved Files, "Mark all resolved", "Commit and …"/"Abort …" buttons; replaces the tab banner.
- Submodules: list with status (not initialized, out of date, modified), Update/Initialize, out-of-date hint after checkout and pull, double click opens in a new tab, section always shown with its count like GitKraken. No add/remove.
- Errors as non-modal toasts (bottom left like GitKraken) with plain-language text, Details and Copy; a modal only when a decision is needed; plain-language texts for common Git errors.
- Undo coverage (ADR-043): stash push and drop, stage/unstage, "mark resolved", the local part of pull, remotes and upstream, submodule update; settings are not undo entries (ADR-043 amended).
- Also done: STASHES folders and rename, multi-selection with bulk delete, palette settings toggles and deep links (Ctrl+Shift+P), commit prompt button, WSL notice and trust prompt; fixes: panel toggles in the status bar, Classic Dark removed (ADR-054).

Details: [`milestones/M12-workflow-polish.md`](milestones/M12-workflow-polish.md).

### M13 – Git flow graph layout (done)

When Git flow is initialized, an optional layout draws the graph like the classic Git flow diagram: fixed lane groups from left to right (production, hotfix, release, development, feature/other), one color per type, built on `LaneHints` (M2-15).

- Membership of commits not on a live branch: production and development are their first-parent chains (production wins where both meet); every other first-parent segment is classified by where it forks off and where it is merged: from production into production (and development) = hotfix; from development into production (and development) = release; from development only into development = feature; unmerged = branch prefix, else feature.
- Priority: live branch prefix > Git's default merge message ("Merge branch 'feature/x' into develop") > topology > feature. "Merge branch 'develop' of …" counts as development.
- Group widths over the whole history (as `LaneHints` does), never per viewport. Unknown segments go to the feature group in a neutral color with the tooltip "Branch type unknown".
- Toggle in the graph column menu (M11), the palette and Preferences → Repository → Gitflow; disabled with a reason when Git flow is not initialized. Optional: names of deleted branches from merge messages as faded labels. Gitloom extension (UX-PARITY).
- Planning update 4: branch, remote branch and tag menus (Create branch here, Reset to this commit, Copy commit sha) and file menus (File blame, external diff tool also for commit files, Discard for staged files) like GitKraken.

Details: [`milestones/M13-gitflow-graph-layout.md`](milestones/M13-gitflow-graph-layout.md).

### M14 – Commit details like GitKraken (done)

Commit details like GitKraken: framed message box that edits unpushed commits by a click without a rebase (ADR-051), author block with co-authors and parent links, file list with summary, sort, Path/Tree and all files, relative time markers in the graph. Details: [`milestones/M14-commit-details.md`](milestones/M14-commit-details.md).

### M15 – Polish before 1.0.0 (done)

Findings of the maintainer after M14 (2026-11-13): the conflict view handles UTF-16 and 8-bit text files; the repository editor picker returns to the global setting and shows short labels; Git flow proposes `init.defaultBranch` when neither `main` nor `master` exists; GITFLOW rows finish by a hover flag and the Gitflow layout is marked experimental; a narrow Graph column clamps overflowing lanes to its right edge, so every commit stays visible (one line at the minimum, like GitKraken); the commit message is edited through a pencil icon, with the commit message prompt for that commit in the editor; calmer start screen buttons; diff header as icons with Blame and a minimap in Inline and Split. Planning update 6: the author of unpushed commits can be changed from the commit menu (also for several commits) and in the message editor, which now looks like the commit panel (ADR-051 amendment). Details: [`milestones/M15-polish.md`](milestones/M15-polish.md).

### M16 – Theme system (done)

Ten built-in themes instead of Dark and Light (Dark, Light, Dark+, Light+, Monokai, GitHub Dark, GitHub Light, Solarized Light, Warm Dark, Warm Light), chosen in Preferences → Appearance or the command palette; System uses one dark and one light theme of the user's choice. The palette becomes runtime data with ten main colors and derived secondary colors; every theme brings its lane colors, Git flow colors (feature branches as a list of 1–4 colors, one entry = fixed color) and an embedded syntax theme. Themes are colors only; the graph style tokens of Classic Dark stay removed (ADR-054, ADR-058). Details: [`milestones/M16-theme-system.md`](milestones/M16-theme-system.md).

### M17 – Theme editor (done)

Own themes: duplicate any theme, edit main, secondary, lane and Git flow colors and the syntax theme in Preferences → Themes, check them in a preview that cannot make the settings unreadable, save them as JSON files, import and export. Details: [`milestones/M17-theme-editor.md`](milestones/M17-theme-editor.md).

### M18 – Theme revision (done)

Dusk (colors of Ayu Mirage as Zed shows it) replaces Dark and becomes the default dark theme; Studio Dark keeps the Dark+ UI colors and gets a real Dark+ syntax look from an embedded syntax theme of its own; themes renamed without product names (Midnight, Studio Light, Sepia, Daylight) with migration of old ids in `settings.json`; themes move from their own Preferences category to a sub-page of Appearance ("Manage themes…"). Planning update 14 (finding #52, M18-06): switching the active tab closes diff, blame and file history of the tab that is left, so returning shows the graph. Six tasks (M18-01 … M18-06). Details: [`milestones/M18-theme-revision.md`](milestones/M18-theme-revision.md).

### M19 – History files and visible failures (done)

Files of a commit and entries of the file history open in the external editor in the state of that commit (a read-only copy in the temp folder; the real file when the commit is HEAD and the file is unchanged), also for commits on branches that are not checked out. Every action that cannot run or fails says so and why (tooltip before, toast after; ADR-044 amendment), starting with the programs Gitloom launches, plus an audit of silent refusals. Planning update 15 (findings #53 and #54), ADR-061. Four tasks (M19-01 … M19-04). Details: [`milestones/M19-history-files-and-failures.md`](milestones/M19-history-files-and-failures.md).

### M20 – Tool list instead of presets (done)

Preferences → External tools has no hard-coded editor and tool presets any more: the user builds a list of tools (name plus commands for opening, diffing and merging) and picks one entry for each purpose, and a fresh installation has exactly one entry, VS Code, which can be edited, deleted and restored. Details: [`milestones/M20-tool-list.md`](milestones/M20-tool-list.md).

Finding #58 (planning update 19, branch `fix/edit-exclusive-commits`, on `develop`): message and author of a commit can only be changed when no other local branch and no tag contains it (`EditBlock::SharedWith`, ADR-051 amendment); the notes "<ref> keeps the old commit" are gone; a stash whose base commit is no longer in the history is drawn without a line. Checklist 7u.

Findings #67 and #68 (planning update 29, branch `feature/ref-menu-order-and-ref-overflow`, not merged: waiting for the maintainer's screenshot review): every ref menu (local branch, remote branch, tag) starts with the navigation group, Checkout (if any) and Create branch here, before fast-forward, merge and rebase; Reset joins the delete group. A graph row with several refs expands on hover into a list of all its refs as full pills below the row (double click, right click and drag act on that ref); a click on "+N" pins the list until a click elsewhere or Esc; scrolling, another selected row, a context menu and a drag close it. ADR-067, checklist 7zd.

Finding #66 (planning update 28, branch `feature/flow-avoid-crossings`, on `develop`): in the Gitflow layout, lanes that stay open longer lie further out than lanes that end sooner, so the fork and merge arcs of short branches no longer cross them. Per-repository option "Avoid crossing lines" (`gitloom.flowAvoidCrossings`, default on, only with the Gitflow layout); `git-graph` assigns lanes with lookahead (`LayoutOptions::avoid_crossings`, `crossings()` as metric); the default layout is unchanged. ADR-066, checklist 7zc.

Finding #65 (planning updates 27 and 28, branches `feature/head-highlight` and `fix/head-highlight-halo`, on `develop`): the checked-out branch is easy to find in the graph. The HEAD commit's node (initials, avatar, merge point, detached HEAD) has a halo ring in the lane color, as wide as the branch lines (`LINE_WIDTH`), with a 2.5 px gap, mixed towards the text color until it has 3:1 on the graph, the selected and the hovered row; stash nodes and the WIP row never have one. The pill keeps its normal look (the solid, bold pill of update 27 was dropped in update 28). Graph and theme preview only; context menus unchanged. ADR-065, checklist 7zb.

Finding #64 (planning updates 25 and 26, branch `feature/context-menu-look`, on `develop`): context menus show ref names in a style chosen in Preferences → Appearance ("Names in context menus": Plain, Colored by default, Pills; `menu_ref_style`), in the lane color of the ref's commit (fallback: the kind's color; tags stay yellow), and the graph pills use the lane color too. Main and dangerous actions, including the stage, discard, editor, diff tool, blame, history and file location entries of the file menus, have a Lucide icon in a column on the left (`MenuEntry` icon and tone, rich label with a plain-text accessor); reset/delete/drop stash/discard use the danger color. The shortcut a menu shows runs its entry while the menu is open (on the menu's own target; a disabled entry shows its reason). Header, submodule and column menus are unchanged. ADR-064, checklist 7za.

Finding #62 (planning update 23, branch `feature/toolbar-file-manager`, on `develop`): the toolbar has a "Folder" button between Editor and the gear (`ToolbarAction::FileManager`, icon `FolderOpen`) that sends `Message::OpenFileManager` like Alt+O; tooltip "Open this repository in the file manager (Alt+O)" from the action registry; always enabled while a repository tab is open, also during operations and write blocks (it only reads), disabled only with a reason from `action_block(OpenFileManager)`; follows "Show toolbar labels" and the compact mode. It fits at the narrowest labelled width (1 100) and, compact, at the window minimum, with and without the Editor button (layout test), so the compact threshold is unchanged. Intentional deviation in UX-PARITY. Checklist 7y.

Finding #61 (planning update 22, branch `fix/lock-recovery`, on `develop`): an orphaned Git lock file no longer has to be deleted by hand. The lock dialog shows the lock's path and age and offers "Delete lock & retry", which deletes it and runs the same operation again; disabled with the reason while a Git process (process list via `sysinfo`) or a Gitloom operation runs; `git_core::lockfile` deletes only `*.lock` regular files inside the Git directory (ADR-049 amendment). Checklist 7x.

Finding #60 (maintainer's planning update 20 / "Fund #59", renumbered to planning update 21 and finding #60 because those numbers were already used by the left panel selection fix; branch `fix/not-a-repo-recovery`, on `develop`): "Not a Git repository" is no longer a dead end (ADR-044). Next to "Retry" the message offers "Initialize repository here…" (the init dialog with name and folder set to exactly the folder; `InitOptions::existing_folder` keeps its files and writes README/`.gitignore` only where none exist; the repository opens in the same tab); `git_core::locate::enclosing_repository` searches in the background from the folder up to the drive root (`.git` folder or file; lexical walk, at most 256 folders) and adds "Repository found in <path>" with a primary "Open <name>" (same tab, or focus of the tab that already has it; never automatic). Deviation: only a working tree root opens now (`GixBackend::open_root`): a subfolder shows this message instead of opening its repository silently (M1 behavior), otherwise the subfolder case of the plan could not occur. Missing or unreadable folders (new `Error::Unreadable`) and dubious ownership keep their own messages. Checklist 7w.

Finding #59 (planning update 20, branch `fix/ref-selection-click`, on `develop`): a click on a branch or tag row in the left panel selects it visibly and jumps in one state; Ctrl+click and Shift+click extend the selection and jump to the added or clicked row; selected rows have their own fill. Checklist 7v.

## Non-goals

- Anything that needs a hosting provider's API or an account: pull requests, issues, boards, CI status, creating hosted repositories. Links that open the provider's website are fine.
- Accounts, cloud workspaces, telemetry by default
- AI features (a copyable prompt for the user's own tools is fine, M10)
- Web or Electron based UI

## Ideas backlog

Own ideas and deferred items. To be assigned to milestones with the maintainer.

- **Custom commands (planned first after 1.0.0, maintainer 2026-11-11)**: Preferences page with "+" entries: name, target (repository, branch, remote branch, commit, tag, stash, file), command with placeholders per target (`{commit}`, `{commit.short}`, `{commit.summary}`, `{commit.message}`, `{branch}`, `{remote}`, `{tag}`, `{file}`, `{repo}`) and `{input:<label>}` asked at run time; several lines run as steps and stop at the first failure. Shown in the target's context menu under "Custom commands ›" and in the palette. Version 1 runs `git` only; placeholders are passed as single arguments (no shell, no injection); confirmation on by default; output in a modal with the exit code (optional success toast). Undo restores all local refs and HEAD from a snapshot (working tree and remote effects excluded and named in the dialog). Global and per-entry enable switch; presets: amend message and force push (HEAD), delete remote branch, fetch all with prune, gc. Needs its own ADR (safety, undo). Like Fork and Sourcetree; GitKraken has none.
- **WSL mode (planned after 1.0.0, maintainer 2026-11-11)**: open a repository inside WSL like VS Code/Zed: a `gitloom-agent` (git-core, watcher with inotify, stdio protocol) runs in the distro (`wsl.exe -d <distro> -- gitloom-agent`), the UI stays on Windows. Detection of `\\wsl$` paths offers "Open in WSL (<distro>)"; recent list badge; askpass prompts forwarded to the UI; editor (`code --remote wsl+<distro>`, Zed), terminal (`wsl.exe -d <distro> --cd`) and file manager mapped; identity, signing and SSH from the distro's config. Preparation: ADR-053, M12-14.
- **SSH remote (after WSL mode)**: the same agent on an SSH host (versioned upload like VS Code, hosts from `~/.ssh/config`, x86_64/aarch64 static builds), "Open remote repository…". GitKraken, Fork and Sublime Merge have neither.

- **Interactive rebase keeps prepared messages after a conflict** (M4 known limitation).
- **Revert without changes** (M4 known limitation): offer "Commit empty" instead of Git's error.
- **Autostash conflict notice** (M4 known limitation).
- **Toolbar picker dropdowns** like GitKraken instead of the palette lists (M6-17).
- **Whitespace toggle in the diff header** like GitKraken's ¶ button (show or ignore whitespace changes).
- **Automatic identity** by remote URL or path (`includeIf`).
- **Signing key per identity**.
- **SSH and GPG key generators** in the Preferences; "Use local SSH agent" switch.
- **Commit message generator command**: run a user-defined command with the staged diff on stdin and use its output as a suggestion (same prompt builder as M10; no AI inside Gitloom).
- **Undo history across restarts** and a list of the last actions in the palette.
- **Git LFS** (initialize, status).
- **Desktop notifications**.
- **Integrated terminal** instead of opening the system terminal.
- **macOS notarization** with an Apple Developer ID.
- **More packages**: Flatpak, `.rpm`, an Arch package (cargo-packager's `pacman` format only makes a tarball with a PKGBUILD, ADR-052).
- **winget, Scoop and Homebrew manifests** pointing to the release files.
- **Automatic updates**: download and install instead of a notice.
- **Screen reader support** once iced exposes an accessibility tree.
