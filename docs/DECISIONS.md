# Decisions

Architecture decision records in short form. New entries at the bottom. Change a decision by adding a new entry that supersedes the old one.

## ADR-001 Rust and iced, no webview

- Status: accepted (M0)
- Context: cross-platform is essential; webview-based stacks (Electron, Tauri) were rejected for size and overhead.
- Decision: Rust with iced 0.14 (Elm architecture, wgpu with tiny-skia fallback). egui and Slint were considered; iced won for architecture clarity and license.
- Consequences: custom widgets (graph, diff) are drawn with `canvas`; some widgets (context menus, tooltips with rich content) must be built ourselves.

## ADR-002 Hybrid Git backend

- Status: accepted (M0)
- Decision: reads via gitoxide (`gix`), writes via the `git` executable (from M2), both behind traits in `git-core`.
- Why: gix is fast and needs no external binary for reading. The CLI gives exact Git behavior for writes (hooks, signing, credential helpers, SSH config, rebase edge cases).
- Consequences: without a `git` binary the app is fully usable for browsing, but write actions are disabled with an explanation.

## ADR-003 Threading model

- Status: accepted (M1 plan)
- Decision: `gix::ThreadSafeRepository` in the backend, thread-local conversion per call; all backend calls in `tokio::task::spawn_blocking` via `Task::perform` (iced feature `tokio`). Loads carry a generation counter to drop stale results.
- Why: the UI must never block; gix `Repository` is not `Sync`.

## ADR-004 Graph layout in a pure crate

- Status: accepted (M1 plan)
- Decision: `git-graph` crate without gix/iced; Kahn ordering by commit time; stable lanes without sideways shifting; per-row segments.
- Why: testable in isolation, deterministic, rendering can be virtualized per row.

## ADR-005 GitKraken parity as acceptance criterion

- Status: accepted (M0)
- Decision: layout, interactions and shortcuts follow GitKraken. Intentional deviations are listed in `docs/UX-PARITY.md`. Colors and icons are our own.
- Note: no GitKraken name, logo, icons or other assets are used.

## ADR-006 No demo data in the app

- Status: accepted (M1 plan)
- Decision: `MockBackend` only for tests and the opt-in `mock` feature. Unimplemented actions are disabled with tooltip "Not available yet".

## ADR-007 Git flow

- Status: accepted (M1 plan)
- Decision: `master` (releases, tags), `develop` (integration), `feature/<task-id>-<slug>`, `release/X.Y.Z`, `hotfix/X.Y.Z`. Merges with `--no-ff`. Details in `CONTRIBUTING.md`.

## ADR-008 License

- Status: accepted (M6 plan, 2026-11-03; replaces the provisional MIT OR Apache-2.0)
- Decision: GPL-3.0-or-later. Dependencies must have GPL-3.0 compatible licenses,
  checked by `cargo-deny`; third-party notices ship with every package.
- Why: maintainer decision; forks and redistributed builds stay open source.
- Implementation (M6-03): `LICENSE` holds the GPL-3.0 text, the workspace declares
  `GPL-3.0-or-later`, our crates are `publish = false`. `deny.toml` allows only
  GPL-3.0 compatible licenses (checked against the tree); `cargo deny` runs in
  `check.sh` (skipped with a hint when missing) and in the CI job "Licenses and
  advisories". `scripts/third-party-licenses.sh` (cargo-about, `about.toml`) writes
  `THIRD-PARTY-LICENSES.md` (all crates of the release targets with license texts,
  plus Lucide icons) and `crates/app/assets/third-party.tsv` (the list in the About
  dialog); `--check` fails in CI when either is stale or misses a crate of `cargo tree`.
  Where a crate offers a choice, the most permissive license is listed.

## ADR-009 Privacy

- Status: accepted (M0)
- Decision: no telemetry, no accounts, offline by default. Features that contact the network (avatars, update check) are opt-in.

## ADR-010 Native folder dialog via rfd

- Status: accepted (M1)
- Decision: `rfd` 0.17 (`AsyncFileDialog`) with its default backends: Win32 on Windows, AppKit on macOS, XDG desktop portal over D-Bus on Linux (no GTK build dependency).
- Consequences: Linux needs a running `xdg-desktop-portal`; without it the dialog silently returns nothing. The start screen therefore also accepts a typed path (see UX-PARITY deviations).

## ADR-011 Lane layout stored as runs

- Status: accepted (M1-15)
- Context: rust-lang/rust keeps up to 254 lanes open; one `Through` segment per lane and row meant 17.8 million segments (142 MB) for 100 000 commits.
- Decision: `git_graph::Layout` stores per row only the node and its curve segments (`IntoNode`, `FromNode`), plus vertical runs of `Through` segments with a checkpoint index every 64 rows. `Layout::row(i)` rebuilds the same `Row` as before; `Layout::rows()` iterates all rows.
- Consequences: memory is proportional to edges instead of rows × lanes; layout got faster (27 ms → 8 ms for 100k synthetic commits). Callers use `row(i)` / `len()` instead of a public `rows` vector.

## ADR-012 Memory target counts private memory

- Status: accepted (M1-16, maintainer)
- Context: with rust-lang/rust loaded, total RSS was 396 MB, of which 208 MB were pack files memory-mapped by gix. These pages are file-backed page cache that the OS can drop at any time.
- Decision: memory targets apply to private memory (heap and anonymous mappings, i.e. `RssAnon` on Linux). Memory-mapped pack files are reported separately and not counted.
- Consequences: M1 meets its 300 MB target (146 MB private). `docs/PERFORMANCE.md` lists both numbers.

## ADR-013 CliBackend for writes

- Status: accepted (M2 plan)
- Decision: all write operations run the `git` executable through `CliBackend`
  (argument lists, no shell, `GIT_TERMINAL_PROMPT=0`, `LC_ALL=C`, no interactive editor,
  messages via stdin, no console window on Windows). Minimum Git version 2.34.
  One write operation at a time per repository; reads continue in parallel.
- Why: exact Git behavior for hooks, signing, config and credential helpers.
- Consequences: without a suitable `git`, the app stays read-only with a clear reason.

## ADR-014 Undo model

- Status: accepted (M2 plan)
- Decision: per-tab in-memory undo/redo stacks. Commit and amend are undone with
  `git reset --soft` to the recorded previous HEAD, only if HEAD still equals the
  recorded value. Discards are made undoable by writing the affected worktree files
  as blobs (`git hash-object -w`) before discarding and restoring them on undo.
- Why: no extra storage, works for tracked and untracked files, safe preconditions.
- Consequences: undo history is lost on restart; snapshot blobs are unreferenced and
  pruned by `git gc` after the usual grace period.
- Extension (M3-12): checkout, branch create/delete/rename and tag create/delete are
  `git_core::RefChange` entries; undo/redo checks that HEAD or the ref is still where
  the change left it (otherwise "the repository changed") and replays the inverse
  Git command. Not undone: the stash made by "Stash and checkout", the remote side of
  a branch rename; restored annotated tags are new tag objects with the same message.
  Network operations are not undoable and clear the redo stack.
- Extension (M4 plan): a hard reset is undoable by snapshot: before the reset the index
  tree (`git write-tree`) and every changed worktree file (blob, `--no-filters`) are
  recorded; undo restores HEAD, index and files.
- Extension (M9-02, ADR-043): stash pop and apply are undoable by snapshot, with and
  without conflicts. Before the command: HEAD, the index tree, the files the stash
  touches (its working tree, index and untracked paths against its base; blobs without
  filters), the stash commit, its reflog message and list position. Undo requires HEAD
  unchanged, runs `git read-tree` (which also clears unmerged entries), writes the files
  back, deletes files the stash created (and folders left empty), and if the command
  dropped the stash puts it back at its old position (`git stash drop` of the newer
  entries, `git stash store` of all of them in order). If a touched file changed after the
  command, the user confirms first. Redo pops/applies the same stash commit again and is
  refused when it is no longer listed.

## ADR-015 Context menus and modals in M2

- Status: accepted (M2 plan)
- Decision: build context menu and modal infrastructure in M2 instead of M3,
  because discard, stash and file actions need them.

## ADR-016 Release builds

- Status: accepted (updated in the M6 plan, 2026-11-03)
- Decision: release binaries are built and published by CI only, from a version tag
  on `master` (`vX.Y.Z`, `vX.Y.Z-rc.N`, hotfixes included), as a draft GitHub release
  with `SHA256SUMS`. Targets: Linux AppImage + tar.gz, macOS universal dmg, Windows x64
  zip + msi, Windows x86 zip + msi as best effort (allowed to fail).
  Signing: Windows via SignPath Foundation (free for open source, needs the public
  repository and builds on public CI); macOS ad-hoc signature without notarization;
  Linux unsigned with checksums. The repository goes public with the first release
  candidate so that SignPath can sign 1.0.
- Why: signed Windows binaries avoid SmartScreen warnings without a paid certificate;
  macOS notarization (Apple Developer ID) is deferred to the backlog.

## ADR-017 Autonomous task merges

- Status: accepted (M2), extended by ADR-034 (no questions within a milestone, autonomous releases)
- Decision: Claude Code merges finished feature branches into `develop` itself when
  all acceptance criteria are met and `./scripts/check.sh` is green, then pushes
  `develop`. The maintainer is asked only for plan deviations, scope questions,
  maintainer-only actions and releases.

## ADR-018 Working tree diffs use Git's filter pipeline

- Status: accepted (M2-04)
- Decision: before diffing against the index, working tree content runs through gix's `convert_to_git` pipeline: eol conversion (`core.autocrlf`, `.gitattributes` `text`/`eol`), `ident`, and configured external `filter.<name>.clean`/`process` drivers (e.g. Git LFS). If the pipeline fails (driver missing or failing), the diff view shows "Filtered file – diff not available" with the reason.
- Why: the diff then equals `git diff`, so patches built from it (hunk/line staging, M2-07) apply cleanly; running the configured drivers is what Git itself does.
- Consequences: external filter programs run in the background when such a file's diff is opened.

## ADR-019 Askpass and credentials

- Status: accepted (M3 plan)
- Decision: Gitloom never stores credentials. Network commands run with
  `GIT_ASKPASS` and `SSH_ASKPASS` pointing to the Gitloom executable in askpass mode
  (`gitloom --askpass "<prompt>"`, small modal window, answer on stdout) and
  `SSH_ASKPASS_REQUIRE=force`. Credential helpers and ssh-agent are used first, as
  configured by the user.
- Why: works with every credential setup without security-sensitive storage in Gitloom.
- Implementation note (M3-02): Git and SSH start the askpass program with the prompt as
  the only argument (no extra flags possible), so Gitloom recognizes askpass mode by the
  environment variable `GITLOOM_ASKPASS=1`, which `CliBackend` sets for its Git processes;
  `gitloom --askpass "<prompt>"` works as well. Password/passphrase/PIN/token prompts are
  masked, SSH host key questions get Yes/No buttons, failures get a hint in the error dialog.
- Addendum (M4-02): the same executable also acts as Git's editor (ADR-021). Editor calls
  are recognized by their first argument (`--git-editor=sequence|message <file>`) before
  askpass mode is checked; `GITLOOM_EDITOR=1` is set for them.

## ADR-020 Network operations and auto-fetch

- Status: accepted (M3 plan)
- Decision: network operations are write operations (one at a time per repo), show
  progress parsed from `--progress` and can be cancelled (process tree kill).
  Auto-fetch is on by default every 5 minutes, yields to user operations and is
  skipped during merge/rebase states.
- Note: this is network access by default; it only contacts remotes the user
  configured, so it does not conflict with ADR-009.

## ADR-021 Gitloom as Git editor

- Status: accepted (M4 plan)
- Decision: Git commands that would open an editor run with `GIT_SEQUENCE_EDITOR` and
  `GIT_EDITOR` pointing to the Gitloom executable in editor mode (env flag like askpass,
  ADR-019, plus the path of a prepared file). Editor mode copies the prepared todo list or
  message into the file Git passes and exits 0; without preparation it exits 1, so Git
  aborts cleanly. Editor mode never starts a UI.
- Why: interactive rebase, reword, squash, merge and revert messages need editor input;
  terminal editors would hang a GUI process. Preparing the content in the UI first keeps
  every command non-interactive.
- Implementation note (M4-02): `GitWriter::run_editing(args, EditorInput)` writes the todo
  list and a queue of commit messages (`message-0001`, ...) into a private temp directory
  (`GITLOOM_EDITOR_DIR`, removed afterwards) and sets
  `GIT_SEQUENCE_EDITOR='<exe>' --git-editor=sequence` and
  `GIT_EDITOR='<exe>' --git-editor=message` (shell-quoted, since Git runs editors through
  `sh`; forward slashes on Windows). Each message editor call consumes the next message, so
  one interactive rebase with several rewords and squashes needs no round trips; an empty
  queue exits 1. All other commands keep `GIT_EDITOR=:`.

## ADR-022 Conflict resolution model

- Status: accepted (M4 plan)
- Decision: the conflict view follows GitKraken: "ours" top left, "theirs" top right with
  checkboxes per hunk and line, editable output below. Data comes from index stages 1/2/3;
  the initial output is `git merge-file -p` (with markers). A pure model in git-core maps
  hunks and lines of both sides to the output; once the user edits the output, the edited
  text wins over the checkboxes (with an indicator and "Reset output"). Line endings are
  preserved.
- Why: matches GitKraken users' expectations and keeps the logic testable outside the UI.
- Implementation note (M4-05): `git merge-file -p --diff3 --marker-size=31` runs on the
  stage blobs (written to a temp dir, as stored in the index); the long markers keep
  conflict markers committed in the file from being parsed as real ones. The output shown
  to the user uses Git's 7-character markers for open conflicts and, per conflict, the
  picked lines with ours before theirs. Lines keep their terminators, so CRLF content is
  reproduced byte for byte; text typed into the output gets the file's line ending. Saving
  writes the content as a blob, sets it as stage 0 (`update-index --cacheinfo`) and checks
  it out (`checkout-index`), so checkout filters such as `core.autocrlf` apply. Binary and
  delete/modify conflicts offer only "take ours/theirs" (`checkout --ours/--theirs` + `add`,
  or `rm` for the deleting side). `git merge-file` ends both sides of a conflict at the end
  of a file without trailing newline with a newline; the resolved file then has one.

## ADR-023 Settings file separate from the session

- Status: accepted (M5 plan)
- Decision: user preferences live in `<config dir>/gitloom/settings.json` (versioned,
  atomic writes); `session.json` keeps state (tabs, recents, panes, pull mode, hidden
  and soloed branches). `auto_fetch_minutes` moves from the session to the settings
  with a one-time migration. A corrupted settings file falls back to defaults and is
  kept as `settings.json.bak`.
- Why: preferences and state change at different rates; a broken session must not
  reset preferences and vice versa.
- Implementation note (M5-02): the file sits next to `session.json` (same config dir);
  missing and unknown fields fall back to defaults, a newer version or a broken value
  resets the whole file to defaults (backup kept). Writes are debounced (300 ms).

## ADR-024 Git CLI for file history and blame

- Status: accepted (M5 plan)
- Decision: file history (`git log --follow`) and blame (`git blame --porcelain`) are
  read through the Git CLI with `--no-optional-locks`, cancellable by killing the
  process. All other reads stay on gix (ADR-002).
- Why: rename following, `.mailmap` and `blame.ignoreRevsFile` then behave exactly like
  Git; `git` is required since M2 anyway.
- Implementation note (M5-09): both run through `GitWriter::run_network`, which already
  reads stdout in a thread and kills the process tree when its `CancelToken` is set; the
  app cancels by dropping the history view.

## ADR-025 Icon set

- Status: accepted (M5 plan)
- Decision: Lucide icons (ISC license), vendored as SVG files under
  `crates/app/assets/icons/` with the license file, embedded at compile time and
  rendered with iced's `svg` feature, tinted by theme colors. Only icons in use are
  vendored.
- Why: permissive license, consistent line style, no runtime dependency; GitKraken
  assets are not allowed (ADR-005).

## ADR-026 Avatars

- Status: accepted (M5 plan)
- Decision: avatars are opt-in (off by default, ADR-009). When on, Gitloom requests
  `https://gravatar.com/avatar/<sha256(email)>?d=404` with `ureq` (rustls, proxy from
  the environment), caches results and misses for 7 days in the cache dir, runs at most
  4 requests in parallel and only for visible commits. When off, no HTTP client exists.
- Why: privacy by default; the hash, not the email, leaves the machine, and the
  setting says so.
- Implementation note (M5-11): `ureq 3.4` (locked to 3.4.2, the newest release at least
  14 days old), `sha2 0.11`; images through iced's `image-without-codecs` feature plus
  `image 0.25` with only the `png` and `jpeg` codecs, instead of iced's `image` feature,
  which enables every codec of the `image` crate (AVIF encoder, TIFF, …) for nothing.
  Graph nodes overlay an `image` widget on the canvas, because canvas images are not
  clipped round.

## ADR-027 Theme system

- Status: accepted (M5 plan)
- Decision: all colors come from a runtime `ThemePalette`; Dark (default) and Light.
  A "System" option is added only if iced 0.14 can detect the OS theme (result recorded
  here by M5-03). Text colors reach WCAG AA contrast in both palettes.
- Why: light theme parity with GitKraken; one place for colors.
- Result (M5-03): iced 0.14 reports the OS theme (`iced::system::theme()` and the
  `system::theme_changes()` subscription, no extra feature), so "System" is offered. When
  the window system reports no preference (`Mode::None`), Dark is used. Style functions
  pick the palette from the iced theme they receive (`extended_palette().is_dark`).
- Amended by ADR-058.

## ADR-028 Product identity in one place

- Status: accepted (M6 plan)
- Decision: display name, binary name, application id, config/cache/data dir name,
  repository and issue URLs live in one module; code uses only that module. A rename
  would be one task (the name was kept, ADR-033, so no config migration exists).
- Why: "Gitloom" collides with an existing product; the name must be a one-place
  change whichever way the decision falls (kept in ADR-033).
- Implementation (M6-01): `git_core::identity` (`crates/git-core/src/identity.rs`), because
  `git-core` needs env names, temp prefixes and reflog messages and must not depend on
  `app`. `crates/git-core/tests/identity_guard.rs` fails when the name appears in code
  outside that module and test code.

## ADR-029 Crash reports

- Status: accepted (M6 plan)
- Decision: a panic hook writes local crash reports (version, commit, OS, thread,
  message, backtrace) to the data dir, keeps the newest 20 and offers them on the next
  start. Nothing is uploaded.
- Why: users can attach a report to an issue; privacy by default (ADR-009).
- Implementation (M6-05): `crates/app/src/crash.rs`. Reports are
  `<data dir>/crashes/<UTC>Z.txt` (Linux `~/.local/share/gitloom/crashes`, macOS
  `~/Library/Application Support/Gitloom/crashes`, Windows `%APPDATA%\Gitloom\data\crashes`).
  The hook is installed after the askpass/editor checks, so helper processes never
  write reports. Panics on other threads are reported too ("had an internal error"
  instead of "closed unexpectedly"). `shown.txt` lists the reports already offered; the
  next start offers the newest unseen one in the status bar ("Open report folder",
  "Copy report", "Dismiss"). The panic message is written as is (a path inside it is
  not filtered). Release builds keep the symbol table (`strip = "debuginfo"`) so
  backtraces name functions; Windows MSVC builds have no PDB in the packages, so their
  frames may stay unnamed. Debug builds panic at start when `GITLOOM_DEBUG_PANIC`
  names a directory (integration test).

## ADR-030 Update check

- Status: accepted (M6 plan)
- Decision: opt-in, off by default; at most once per day the latest GitHub release is
  requested via `ureq`; a newer version shows a status bar notice with a link. No
  download or installation; pre-releases only for pre-release builds.
- Why: ADR-009 (network features are opt-in); installers differ per platform, so
  automatic updates are a backlog item.
- Implementation (M6-06): `crates/app/src/update.rs`. Preferences → General → "Check
  for updates" (off). The check requests
  `api.github.com/repos/<owner>/<repo>/releases?per_page=30` (derived from
  `identity::REPOSITORY_URL`; the list instead of `/releases/latest`, which hides
  pre-releases), takes the version from the tag and skips drafts. The time of the last
  attempt and the dismissed version are stored in the session file (`update`); a failed
  request also waits a day and stays silent. The `ureq` agent is created only when a
  check runs; with the setting off nothing is scheduled.

## ADR-031 Packaging

- Status: accepted (M6-08)
- Decision: `cargo-packager 0.11` (installed as a tool, not a dependency) builds AppImage,
  macOS `.app`/`.dmg` and Windows `.msi` from `[package.metadata.packager]` in
  `crates/app/Cargo.toml`, so name, version and description come from Cargo.
  `scripts/package.sh` (Linux, macOS) and `scripts/package.ps1` (Windows x64/x86) build the
  local platform's packages into `dist/`; the plain archives (`.tar.gz` with binary,
  licenses, desktop entry, metainfo and icon; `.zip` with exe, licenses, README) are made
  by the scripts. macOS: arm64 and x86_64 builds joined with `lipo`, packaged as
  `universal-apple-darwin`, ad-hoc signed (`codesign -s -`) before the dmg is made.
  Every package carries `LICENSE` and `THIRD-PARTY-LICENSES.md` (AppImage
  `usr/lib/gitloom/`, msi and zip next to the exe, app bundle `Resources/`), where the
  About dialog finds them.
- Install scope: the MSI uses cargo-packager's WiX template, which installs per machine
  (elevation). A per-user MSI needs a custom WiX template with registry key paths for
  every component (ICE38/ICE64), which cannot be validated without Windows; the portable
  zip is the per-user option. AppImage, tar.gz and dmg need no installation rights.
- Linux: AppImage and tar.gz are built on the oldest Ubuntu LTS runner (22.04, glibc 2.35)
  in the release workflow; builds on newer systems need a newer glibc. linuxdeploy runs
  with `APPIMAGE_EXTRACT_AND_RUN=1` (no FUSE needed); appimagetool needs `file`.
- MSI version (1.0.0-rc.1): WiX accepts only numeric versions, so `package.ps1` passes
  cargo-packager a generated configuration (with `name` and `binariesDir`, which
  `--config` needs) whose version `1.0.0-rc.N` becomes `1.0.0-N`; cargo-packager turns that
  into the MSI version `1.0.0.N`. Windows Installer ignores the fourth field for upgrades,
  so the final 1.0.0 replaces a release candidate. File names keep `1.0.0-rc.N`.
- Why: one configuration for three installer formats; fallbacks were not needed.

## ADR-032 CI budget until the repository is public

- Status: superseded (repository public since 2026-11-06)
- Decision: Linux check and MSRV run on every push and pull request. Windows and macOS
  run only on pushes to `master` and `release/**`, on tags and via `workflow_dispatch`.
  Runs are grouped per ref with `cancel-in-progress`. Before every merge the maintainer
  workflow runs `./scripts/check.sh` and clippy for the Windows target locally.
- Why: private repositories bill Windows and macOS minutes at a multiple of Linux; the
  budget is limited until the repository is public (M6-11). Revisit after that.
- Superseded (2026-11-06): the repository is public, standard runners are free, so CI runs
  Linux, Windows and macOS on every push and pull request again.

## ADR-033 Keep the name Gitloom

- Status: accepted (maintainer, 2026-11-05; supersedes the rename decision of 2026-11-03)
- Context: the M6 plan intended a rename because "GitLoom" exists as a product (an
  LLM-memory SaaS, GitHub org `gitloom`, crate `gitloom` on crates.io) and several small
  Git tools use similar names (e.g. `AidinD/git-loom`, `pedrohperalta/gitloom`). A check on
  2026-11-05 confirmed all of this. Alternatives were brainstormed; none was clearly
  better. Trademark and domain checks were not done.
- Decision: keep the name "Gitloom" for 1.0. The repository is
  `github.com/a-denisov-psb/gitloom`; the application id is derived from the GitHub
  account (`io.github.a_denisov_psb.Gitloom`) because no own domain exists. The collision
  is a known and accepted risk (discoverability, possible trademark objection).
- Consequences: no rename migration (config dir `Gitloom` stays); the values in
  `git_core::identity` are final; the crate is not published on crates.io under this
  name (taken). A later rename stays possible as one task because of ADR-028. ADR-031 is
  reserved for M6-08 (packaging), so the numbering has a gap until then (filled by M6-08).

## ADR-034 Autonomous milestone execution

- Status: accepted (maintainer, 2026-11-06; changes the workflow of ADR-017)
- Decision: Claude Code works through a whole milestone without asking back, one Claude
  Code chat per milestone.
  - Plan gaps, contradictions and design questions are decided by Claude Code itself: the
    most conservative variant that is closest to GitKraken. The decision is recorded as an
    ADR (architecture or dependencies) or as a deviation note in the milestone file or
    `docs/UX-PARITY.md`, and mentioned in one sentence in the report.
  - Claude Code stops only for:
    (a) CI is red and still not fixed after two fix attempts;
    (b) maintainer-only actions (certificates, secrets, accounts, domains, money): skip
    these tasks, record them under "Maintainer to-dos" in `docs/HANDOVER.md`, continue;
    (c) irreversible actions outside the repository;
    (d) scope extension by new features. Reducing scope or moving items to the ideas
    backlog is allowed, with a note in the milestone file.
  - The release at the end of the milestone is fully autonomous (`/release`):
    `release/X.Y.Z`, merge into `master`, tag `vX.Y.Z`, push `master` and the tag, merge
    back into `develop`. Preconditions: `./scripts/check.sh` green, clippy for the
    Windows target green, CI on `develop` green.
- Why: the maintainer's role moves from approving every step to planning milestones and
  reviewing results; stops are reserved for things only the maintainer can do or undo.
- Consequences: `CLAUDE.md`, `.claude/commands/` and `.claude/settings.json` allow
  pushing `master` and tags as part of `/release`. Force-push, `reset --hard`, `rebase`
  and `clean` stay denied. Reports are one line per task and one report per milestone.
- Amended by ADR-042: until 1.0.0 a milestone ends without a release; Claude Code continues with the next planned milestone.

## ADR-035 Headless UI checks with iced_test

- Status: accepted (M6-03)
- Context: UI tasks must be checked by hand, but keyboard input never reached the
  window in the WSLg setup, and screenshots of the Windows desktop fail while it is
  locked.
- Decision: `iced_test 0.14` (iced's own simulator, MIT) is a dev-dependency of the app.
  `crates/app/src/ui_check.rs` renders the real `App::view` headless, clicks widgets by
  their text, types keys and writes PNG snapshots to `target/ui-snapshots/`. The checks
  are `#[ignore]`d (they need a renderer) and run with
  `ICED_TEST_BACKEND=tiny-skia cargo test -p gitloom ui_check -- --ignored`.
- Consequences: snapshots use iced's Fira Sans test font instead of the system font;
  the release binary is unaffected (dev-dependency only). A real window check stays
  part of the release checklist (M6-13).

## ADR-036 App icon and platform metadata

- Status: accepted (M6-04)
- Decision: the icon master is `crates/app/assets/app-icon/icon.svg` (own design: two Git
  lanes woven like loom threads). `scripts/app-icon.sh` renders the PNG sizes 16–1024,
  `icon.ico` (PNG entries) and `icon.icns` (PNG entries) with `resvg 0.48`
  (dev-dependency, newest release at least 14 days old). The window icon is the
  embedded 256 px PNG; on Linux the window's application id is `identity::APP_ID`, the
  name of the `.desktop` file. Windows executables get a version resource and the icon
  from `build.rs` via `winresource 0.1` (build-dependency, MIT; runs only for Windows
  targets, uses `rc.exe` or MinGW's `windres`). Desktop file, AppStream metainfo and the
  macOS `Info.plist` keys live in `packaging/`; a test checks them against
  `git_core::identity`. Minimum macOS version: 11.0 (first release with universal
  binaries).
- Why: one reproducible source for every icon format without image tools on the
  build machine.

## ADR-037 Native Git flow

- Status: accepted (M7 plan, 2026-11-06)
- Decision: Git flow (initialize, start, finish for feature, release and hotfix) is implemented in Gitloom on top of the existing `GitWriter` operations; the `git-flow` CLI is neither required nor called. The configuration uses git-flow's keys (`gitflow.branch.master`, `gitflow.branch.develop`, `gitflow.prefix.feature|release|hotfix|versiontag`) in the repository config, so repositories initialized by the CLI, GitKraken or Gitloom are interchangeable; unknown `gitflow.*` keys are kept. A running finish is persisted in `.git/gitloom/gitflow-finish.json` and resumed after conflicts or a restart. Finish never pushes.
- Why: GitKraken works without the CLI; the CLI is not installed everywhere (and differs between nvie and AVH editions); native steps get Gitloom's conflict handling, progress and undo.
- Undo (M7-11, extends ADR-014): a finish is one undo entry recording every touched ref and the checked-out branch before and after; undo/redo move refs only (commits and the tag object stay) and refuse when a ref moved meanwhile.
- Consequences: Gitloom's finish follows GitKraken's documented behavior, which may differ from a CLI edition in details (e.g. hotfix while a release branch exists); differences are listed in `docs/UX-PARITY.md`.

## ADR-038 Diff view modes

- Status: accepted (M7 plan, 2026-11-06)
- Decision: the diff view has three modes (Hunk, Inline, Split), one global setting. Hunk mode keeps today's 3-line-context data. Inline and Split load a full-context diff (`DiffContext::Full`, one hunk for the whole file) from the same diff pipeline. In Inline and Split, staging works by lines and by change blocks; a block action is turned into a line selection and applied through the existing line staging path (`build_patch`).
- Why: no regression risk for Hunk mode, no second patch builder; full context is needed anyway to render whole files.
- Consequences: switching modes reloads the diff in the background; the 2 MB diff limit applies to all modes.

## ADR-039 M7 on develop before 1.0.0

- Status: superseded by ADR-042 (maintainer, 2026-11-09)
- Decision: M7 starts on `develop` while 1.0.0 is still in release candidates (rc.2 tagged, not published). `master` (`v1.0.0-rc.2`) is the 1.0 line: further release candidates and 1.0.0 itself (M6-15) are made from `master` with `hotfix/1.0.x`-style branches (`release/1.0.0` from `master` for the final version), never from `develop`; each such fix is merged back into `develop`.
- Why: the remaining M6 steps wait for the maintainer (publishing, SignPath, checklist run); development should not stall, and 1.0 must not contain M7 work.
- Consequences: `/release` for M6-15 branches from `master`, not `develop`; CHANGELOG `[Unreleased]` on `develop` collects 1.1 changes, fixes for 1.0 get their own section on the 1.0 line.

## ADR-040 M8 on develop before 1.1.0

- Status: superseded by ADR-042 (maintainer, 2026-11-10)
- Decision: before the first M8 merge, `release/1.1.0` is branched from `develop` (M7 complete including the follow-ups M7-15 … M7-18 and the rc.3 merge-back). It is the 1.1 line: M7-13 (version, CHANGELOG date, tag) happens there after `v1.0.0`; fixes for 1.1 are made on it and merged back into `develop`. `develop` continues with M8. In `develop`'s CHANGELOG the M7 entries move from `[Unreleased]` to a section `## [1.1.0] - unreleased`; `[Unreleased]` collects M8 only.
- Why: same reasoning as ADR-039: development does not wait for the maintainer's release steps, and 1.1 must not contain M8 work.
- Consequences: three lines exist for a while (`master` 1.0, `release/1.1.0`, `develop`); a fix for 1.0 is merged from `master` into `release/1.1.0` and `develop`; `/release` for M7-13 runs on `release/1.1.0`.

## ADR-041 Identities and per-repository Git settings

- Status: accepted (M8 plan, 2026-11-10)
- Decision: Gitloom keeps a list of identities (name and email only) in `settings.json`. A repository's identity, SSH key and Git flow live in Git's own configuration (`user.name`/`user.email`, `core.sshCommand`, `gitflow.*`) and are read from it with their origin. Gitloom writes the repository config only on an explicit choice, and the global config only for the default identity while "Keep the global Git config updated with the default identity" is on. SSH keys are referenced by path (`ssh -i "<key>" -o IdentitiesOnly=yes`), never copied; passphrases are not stored. A `core.sshCommand` that Gitloom did not write is replaced only after confirmation.
- Why: the command line, other clients and Gitloom see the same settings; no hidden per-repository state that drifts from Git's; no secrets in Gitloom's files.
- Consequences: identity and SSH key per repository are Gitloom extensions (GitKraken switches a global profile and has one global key); UX-PARITY lists them as deviations. Automatic selection (`includeIf`), signing keys and a key generator stay in the backlog.

## ADR-042 Single release line until 1.0.0

- Status: accepted (maintainer, 2026-11-11; supersedes ADR-039 and ADR-040, amends ADR-034)
- Decision: no releases or release candidates until 1.0.0. All work happens on `develop`; fixes included. A milestone ends with its report but without `/release`, and Claude Code continues with the next milestone that has a task-level file; if there is none, it stops and asks for planning. M7 and M8 ship with 1.0.0 (M7-13 and M8-10 dropped); `release/1.1.0` is merged into `develop` and deleted; `master` stays at `v1.0.0-rc.4`. 1.0.0 (M6-15) is released from `develop` through `release/1.0.0` after the last planned milestone and the maintainer's full run of `docs/RELEASE-CHECKLIST.md`, only when the maintainer asks. `CHANGELOG.md` collects everything under `[Unreleased]`. Hotfixes on `master` only on request.
- Why: the maintainer is the only user so far; release candidates and per-milestone releases cost time and tokens without feedback. Testing everything once at the end is enough.
- Consequences: the planning chat plans ahead so Claude Code never waits; the workspace version stays `1.0.0-rc.4` until the release; maintainer checks are collected for the final run.

## ADR-043 Undo everything local

- Status: accepted (maintainer, 2026-11-11; extends ADR-014)
- Decision: every local write action in Gitloom can be undone and returns exactly to the state before (HEAD and refs, index including unmerged entries, working tree files, stash list). Means: ref changes (`RefChange`), snapshots of index and files (as for hard reset), `git stash store` for dropped stashes. Not undoable, with the reason shown in `docs/user/undo.md` → "Cannot be undone": push and deletions on a remote, fetch, clone and init (they create a new folder). Every milestone task that adds a write action has the acceptance criterion "undoable, or listed under Cannot be undone with the reason".
- Why: undo makes Git safe for beginners and is a feature GitKraken offers only partly.
- Consequences: gaps are closed in M9 (stash pop/apply, discard of conflicted files, reset on HEAD) and M12 (stash push/drop, stage/unstage, mark resolved, the local part of pull, remotes and upstream, submodule update). Undo history across restarts stays in the ideas backlog.
- Implementation (M12-07, M12-08): `git_core::work_undo` (stage/unstage by index entries of the affected paths or the whole index, mark resolved with file content, stash push/drop), `git_core::remote_undo` (add/remove/rename/URL with all `remote.<name>.*` keys, tracking refs incl. symbolic `HEAD` and the upstreams using the remote; set/unset upstream), `record_pull`/`record_branch_move` (the local part of a pull as a history entry; remote-tracking refs stay), `submodule::switch_update` (checked-out commits per submodule, deinit for ones that were not initialized). Every undo and redo checks the state the action left and refuses otherwise.
- Amended (M12 plan, 2026-11-11): changes in the Preferences or the Git config (identity, SSH key, Gitflow, signing, commit template, general options) are settings, not undo entries; `docs/user/undo.md` lists them under "Cannot be undone" with "change them back in the Preferences".

## ADR-044 No dead ends

- Status: accepted (maintainer, 2026-11-11)
- Decision: no state may leave the user without a visible way back. Every state that blocks normal work (conflicts, a stopped operation, a partly applied command) shows a banner that explains it in plain language and offers Undo or Abort; discard and reset keep working in it. Raw Git output is shown only as details, never as the only explanation.
- Why: a beginner stuck after a stash conflict could neither undo, discard nor reset (2026-11-11).
- Consequences: M9 fixes the stash case and adds a generic banner for conflicted files without an operation; M12 turns error boxes into toasts with plain-language text.

Amendment (2026-11-24, M19, finding #54): an action that cannot run says so, and why, at once and where the user looks. There are two ways. Before: the entry or button is disabled and its tooltip names the reason. After: if it still fails, a toast with a plain-language title, the reason and, where there is one, a button for the way forward (for example "Open Preferences"); details stay under "Details". A failure or refusal never ends only in the status bar, in a log or in nothing. The status bar keeps confirmations of successful actions and passive information. Programs that Gitloom starts (editor, terminal, file manager, links) are covered like Git commands. Every new action states which of the two ways it uses.

Implementation note (fix/editor-launch-and-stash-diff, planning update 17, finding #56): on Windows a program name without an extension is looked up on `PATH` only with the extensions of `PATHEXT`, never as it is: VS Code's `bin` folder holds the shell script `code` next to `code.cmd`, and starting `code` failed with os error 193. A name with an extension is looked up unchanged. The search is the pure function `launch::find_program` (folders, extensions and the file check passed in), used for the editor and the terminal detection. os error 193 ("not a valid Win32 application") has its own plain reason: "This file is not a program Windows can run (for example a script without an extension). Use the .exe or .cmd launcher."

## ADR-045 Clone and init through the Git CLI

- Status: accepted (M10 plan, 2026-11-11)
- Decision: clone runs `git clone --progress` through the network path of M3 (progress, cancel, askpass); init runs `git init -b <branch>` and writes the chosen files, then commits them as "Initial commit" when an identity resolves. Bundled `.gitignore` templates come from github/gitignore (CC0) and are listed in the third-party notices.
- Why: same credential, SSH and hook behavior as every other write (ADR-004 style); no second network stack.
- Consequences: clone and init are not undoable (ADR-043); a failed or cancelled clone must not leave a folder that did not exist before.

## ADR-046 Signing settings in the global Git config

- Status: accepted (M10 plan, 2026-11-11)
- Decision: Preferences → Signing reads and writes `gpg.format`, `user.signingkey`, `gpg.program`, `commit.gpgSign` and `tag.gpgSign` in the global Git config, like GitKraken's global GPG preferences. Repository-level values are shown read-only as overrides. Gitloom never stores or asks for passphrases: GPG uses its pinentry, SSH signing uses the agent. Signature status comes from `git log --format=%G?` in the background.
- Why: Git's own config is the source of truth (ADR-041); the CLI signs every operation consistently.
- Consequences: a signing key per identity or repository stays in the ideas backlog; Windows signing depends on a GUI pinentry (Gpg4win), covered by the release checklist.

## ADR-047 Syntax highlighting with syntect and two-face

- Status: accepted (M11 plan, 2026-11-11)
- Decision: syntax highlighting uses `syntect` with the `two-face` syntax and theme sets in a pure app module (`highlight`) that runs in background tasks. Whole old and new files are highlighted and mapped to diff lines; results are cached per blob id and theme; files over 1 MB or 20,000 lines stay plain. Each Gitloom theme maps to one embedded syntect theme (recorded here when M11-08 picks them); Gitloom keeps its own diff backgrounds.
- Why: syntect is the de-facto Rust highlighter (also behind iced's highlighter); two-face adds the broad language set of bat without hand-maintained grammars.
- Consequences: binary size grows by the syntax set (measured in M11-10); licenses of the bundled syntaxes go into the third-party notices; highlighting never blocks the UI thread.
- Amendment (fix after M15, finding #38): no line limit any more. Files up to 8 MB (`MAX_BYTES`) are highlighted, larger ones stay plain ("Too large for syntax highlighting"); lines over 5,000 bytes (`MAX_LINE_BYTES`, minified or generated data) stay plain while the parser continues on the next line with its state from before the long line. syntect must parse from the top, so "visible part first" is not possible: `highlight::Progressive` works in blocks of 1,000 lines and `highlight::run` hands the lines done so far to the view after every block (each file of a diff on its own thread); the rest stays plain until its block is done. A partial result shares the finished blocks (`Arc` per block), so handing it out costs nothing. The view keeps a `highlight::Job` handle; replacing it (another file, load or theme) or dropping the view stops the job, and results for another file, load or theme are ignored. Only complete results go into the cache. Measured on the Linux container (release, `perf_highlight_progressive`): first block ≈ 30 ms, `crates/app/src/app.rs` (22,671 lines, 899 KB) complete in ≈ 0.9 s, both sides of its diff ≈ 1.0–1.1 s, a 100,000-line file ≈ 1.5 s, frames while results arrive ≤ 22 ms. The pure Rust engine needed 2.7 s for `app.rs`, so the regex engine is now **oniguruma** (`regex-onig`, `two-face/syntect-onig`): the `onig_sys` crate builds the bundled C library with `cc` (MSVC, MinGW and macOS work; cross builds need a C compiler for the target, e.g. `x86_64-w64-mingw32-gcc` for the Windows GNU clippy run); cargo-deny passes (MIT crates), and Oniguruma's own BSD-2-Clause license is added to the third-party notices by `scripts/third-party-licenses.sh`.
- Implementation (M11-08): `syntect` 5.3 and `two-face` 0.5 with the pure Rust regex engine (`regex-fancy`; no oniguruma C library, so the Windows GNU and MSVC builds and cross builds need nothing extra). Themes: Dark uses "OneHalfDark", Light uses "GitHub" (two-face has no "Visual Studio Dark+"; both keep good contrast on Gitloom's diff backgrounds). Syntax by extension, then file name (`Makefile`), then first line (shebang); "Plain Text" counts as unknown. Results are spans per line (byte ranges, RGBA, bold/italic); `highlight::Cache` keeps 64 results per blob id and theme. The bundled syntax and theme licenses come from `two_face::acknowledgement` into `crates/app/assets/syntax-acknowledgements.md` (checked by a unit test) and from there into the notices.

## ADR-048 Theme style tokens and Classic Dark

- Status: Superseded in part by ADR-054
- Decision: `ThemePalette` carries style tokens (row tint, pill style, connector line, header band, column separators, panel shadow, node style) in addition to colors. Dark and Light keep their look through token values; "Classic Dark" uses them for the look of GitKraken 7.5 with own colors (no GitKraken assets).
- Why: one rendering path for all themes instead of theme-specific branches in the views.
- Consequences: new visual details are added as tokens; snapshot tests guard the existing themes.

## ADR-049 Toast notifications and plain-language errors

- Status: accepted (M12 plan, 2026-11-11)
- Decision: errors that only inform appear as toasts at the bottom left (like GitKraken), stacked up to three; errors and warnings stay until closed, info and success close after 6 seconds. Each error toast has a plain-language title and explanation from a catalog in git-core that maps Git's stderr patterns; Git's command and output are available under "Details" and "Copy". Dialogs that need a decision stay modal. The notification location is fixed (GitKraken's setting is not adopted).
- Why: modal error boxes with raw Git output block the work and confuse beginners (ADR-044).
- Consequences: new error cases add a catalog entry with a test; status bar confirmations stay for successful actions.
- Implementation (M12-02): catalog `git_core::explain` (10 entries: lock, unmerged, local changes, rejected push, authentication, network, nothing to commit, not a repository, signing, detached HEAD); `crate::toast` (state, at most three, a fourth pushes out the oldest; timers carry a sequence so hover pauses them) and `ui::toasts` (layer above the app and the Preferences, below menus and dialogs). Informational `Modal::error` dialogs are gone; specific hints (authentication with the SSH key, signing, stale lease) replace the catalog text. The locked index (Retry), rejected push (Pull / Force push) and pull conflicts stay dialogs.

Amendment (2026-12-07, finding #61): the lock dialog offers "Delete lock & retry" (danger style, between Close and Retry; Retry stays the default). The lock is removed only on the user's click, only inside the Git directory (after resolving symbolic links: the repository's Git directory or, for a linked worktree, the common one), only for `*.lock` regular files (no symbolic link, no directory, no `..` in the path), only when no Git process is running (process list: a name `git` or `git.exe` in any case, or one starting with `git-`; checked in the background when the dialog opens and again right before deleting) and no Gitloom operation of the tab is active. A process list that cannot be read keeps the button disabled ("Running Git processes could not be checked"); every other reason is the button's tooltip, a failed deletion an error toast while the dialog stays open, a file that is already gone counts as deleted. The rules are enforced in `git_core::lockfile`, not in the UI; a deletion is logged with `tracing` (info: path and age) and gets no undo entry (the repository's content does not change; listed under "Cannot be undone"). Why: crashed processes leave locks that survive restarts, and the user had to find and delete the file by hand (maintainer's case: `HEAD.lock` on "Checkout develop"). Rejected: automatic clean-up when a repository opens (invisible and risky), deleting only locks older than some age (long hooks and rebases hold locks for a long time), a deletion attempt as the only check (relies on Windows refusing to delete open files). The check is machine-wide, not per repository, so any running Git process (also a long-running one such as `git fsmonitor--daemon`) disables the button: conservative on purpose. Dependency: `sysinfo` 0.38 (`default-features = false`, feature `system`), the last line whose MSRV is 1.88 (0.39 and later need Rust 1.95; raising the MSRV is the maintainer's decision); new crates in the tree: `sysinfo`, `ntapi` (Windows), `objc2-io-kit` (macOS).

## ADR-050 Git flow graph layout by classification

- Status: accepted (M13 plan, 2026-11-11)
- Decision: an optional per-repository layout groups lanes like the classic Git flow diagram (production, hotfix, release, development, feature). Commits get their type from a pure classifier in `git-graph`: first-parent chains of production and development, live branch prefixes, then for deleted branches the merge structure (where a segment forks off and where it is merged) and Git's default merge messages; priority live ref > message > topology > unknown. Lanes come from `LaneHints` (M2-15) with group widths over the whole history.
- Why: commits do not record their branch; fork and merge points plus merge messages recover it for Git flow histories with high reliability, and the topology itself is never changed, only lane placement and color.
- Consequences: unknown segments are shown in a neutral color in the feature group; fast-forward and squash merges appear as development; the classifier must stay linear in the number of commits.

## ADR-051 Edit the message of unpushed commits by rebuilding the chain

Status: accepted (2026-11-11)

Context: GitKraken lets the user edit a commit message by clicking it in the commit details. Changing a message changes the commit id and the ids of all its descendants. For pushed commits this forces a force push and breaks the clones of everyone who pulled. A reword through `git rebase` replays merges and can bring back conflicts that were already resolved. The maintainer decided (2026-11-11) that only commits that were not pushed may be edited this way.

Decision:

- Eligible: commits on the checked-out branch (HEAD or an ancestor of HEAD) that no remote-tracking ref contains (`git for-each-ref --contains <c> refs/remotes`), while no Git operation runs. Detached HEAD: not eligible.
- Mechanism (HEAD included, no rebase, no checkout): commits on the ancestry path from the target to HEAD (`git rev-list --topo-order --reverse --ancestry-path <target>..HEAD`, plus the target) are rebuilt oldest first with `git commit-tree <same tree>`, parents mapped to their rebuilt ids (other parents unchanged), the original author name, e-mail and date, the raw original message (new message for the target; encoding header kept), committer = current identity and time (like amend and rebase). With `commit.gpgSign` true the rebuilt commits are signed (`-S`). Then `git update-ref -m "gitloom: edit message of <short>" refs/heads/<branch> <new head> <old head>`. HEAD stays symbolic, so the index and the working tree are untouched; a moved branch makes the update fail ("the branch changed").
- Eligible only if no other local branch and no tag contains the target (amendment 2026-11-25): the rebuild moves only the checked-out branch, so such a ref would keep the old commits and the graph would show two histories.
- Pushed commits are not editable by click; the tooltip names the remote branch and points to interactive rebase (M4), which stays the explicit way with its own warnings and the force push of M3.
- Undo: `update-ref` back to the old head with the new head as expected value; redo the reverse. One entry "Edit commit message" (ADR-043).

Consequences: no conflicts, also across merges; works with a dirty working tree; signatures of rebuilt commits are renewed or dropped (dialog note when `commit.gpgSign` is false and a rebuilt commit was signed). The old commits stay reachable through the reflog until Git prunes them.

Amendment (2026-11-13, M15-11): the same rebuild also changes the author of one or more eligible commits. Each edited commit may get a new message, a new author (name and e-mail; the author date is kept), or both; all edited commits are rebuilt in one pass from the oldest of them to HEAD and moved with one `update-ref`, so one undo step covers them. Eligibility is checked for every edited commit; a single blocked commit blocks the whole change. Co-author trailers are not touched.

Amendment (2026-11-19, ADR-056): the message of an eligible commit is edited in a modal opened from a button in the commit details header instead of an inline editor. The modal holds the summary, the description, the "Authored by" picker and the commit prompt button (M15-06, M15-11). Where editing is not allowed it opens read-only with the reason. The engine, the eligibility rules and the undo entries are unchanged.

Amendment (2026-11-25, finding #58): an edit is only allowed when no other local branch and no tag contains the target commit. The maintainer found two parallel histories in a test repository where `main`, a tag and a feature branch contained an edited commit. `EditBlock::SharedWith(refs)` blocks the edit and names the refs ("Also contained in main, tag r1 …"); interactive rebase stays the explicit way for shared history, like for pushed commits. Order of reasons: running operation, not on the checked-out branch, pushed, shared. Stashes do not count; a stash whose base commit is no longer in the history is drawn without an edge to it, with a note. `EditFacts::keep_old` and the note "<ref> keeps the old commit" are removed because the case cannot occur any more; a ref created after the check is caught by the check in `rewrite_unpushed`. Consequence: changing a commit that was already merged into another local branch or tagged needs interactive rebase.

## ADR-052 Task runner just and the dist profile

Status: accepted (2026-11-11, maintainer planning update 2)

Context: the maintainer builds on Windows and in WSL. Building a portable exe or the packages needed several commands that differ per platform, and the release builds used the `release` profile, which development uses too (thin LTO, many codegen units). The release workflow built Windows x64/x86, Linux x64 and macOS only.

Decision:

- [`just`](https://github.com/casey/just) is the task runner (`justfile` in the root). Recipes are thin; the logic lives in `scripts/build.sh`/`.ps1` and `scripts/ci-packages.sh`/`.ps1` next to the existing scripts, so it works without `just` too. Windows recipes run in Windows PowerShell (`windows-shell`) and call the scripts with `-ExecutionPolicy Bypass`, so no policy change is needed. `just` is a developer tool only, not a build dependency: CI keeps calling the scripts.
- Cargo profile `dist` (`inherits = "release"`, `lto = "fat"`, `codegen-units = 1`; `strip = "debuginfo"` inherited, ADR-029) for everything that is shipped: `scripts/package.sh`, `scripts/package.ps1`, the release workflow and `just build`. `release` stays the quicker optimized build for development and the release-mode tests in CI.
- `just build <alias>` copies only the binary to `dist/<bin>-<version>-<alias>[.exe]`. Windows from Linux uses the GNU targets with mingw-w64 (the MSVC ABI cannot be linked there); Linux ARM64 from x64 uses `cargo zigbuild` when installed. Targets that cannot be built on the machine print what is missing or point to `just ci-packages` instead of failing with a linker error.
- Release workflow, best effort (`continue-on-error`, like Windows x86, ADR-016): Windows ARM64 (`aarch64-pc-windows-msvc` on `windows-latest`, cross-compiled; not started in CI because the runner is x64) and Linux ARM64 (`ubuntu-22.04-arm`: AppImage and tar.gz, glibc 2.35 like x64). Linux x64 also gets a `.deb` (cargo-packager, depends on `git`).
- Windows ARM64 ships as portable zip only: cargo-packager uses WiX 3.11, which has no ARM64 platform, and an NSIS installer would be a second installer technology with its own upgrade logic. An ARM64 MSI waits for a cargo-packager release with WiX 4 or later.
- No Arch package: cargo-packager's `pacman` format makes a tarball with a PKGBUILD for `makepkg`, not an installable package. Backlog: "More packages".
- `SHA256SUMS` covers every file of the run; the draft release notes get a generated "Files" list, so missing best-effort files are visible.

Consequences: release builds take longer (fat LTO, one codegen unit) and give a smaller, slightly faster binary. Packages of best-effort targets can be missing from a release without failing it. A cross-built Windows GNU exe from `just portable` is for testing; the published Windows packages stay MSVC builds from CI.

## ADR-053 Remote backend readiness (WSL and SSH later)

Status: accepted (2026-11-11)

Context: The maintainer develops in WSL. Opened from Windows through `\\wsl$`, a repository is slow (gitoxide reads many small files over 9P), change notifications are unreliable, and Windows Git sees file modes, line endings, credentials and SSH keys differently from the Git inside WSL. Editors such as VS Code and Zed solve this with an agent that runs inside WSL or on an SSH host while the UI stays local. Gitloom plans the same after 1.0.0 ("WSL mode", then "SSH remote", ROADMAP); until then the code must not grow in a direction that blocks it.

Decision:

- `git-core` stays the only place that touches a repository. Its public API takes and returns plain owned data (no iced types, no `gix` types, no borrowed handles kept by the app across calls; progress and prompts as plain messages over channels), so that it can later be served over a byte stream (serde) without redesign. New API follows this; existing exceptions are listed in `docs/ARCHITECTURE.md` and removed when touched.
- Every process Gitloom starts for a repository (Git, askpass, editor, terminal, file manager) goes through the existing launch helpers; no new direct `Command::new` elsewhere. A later repository location (local, WSL distro, SSH host) can then switch them in one place.
- Paths under `\\wsl$\<distro>\…` and `\\wsl.localhost\<distro>\…` are recognized by `wsl_location`; until the WSL mode exists they get a notice, a polling watcher and a plain-language trust prompt for "dubious ownership" (M12-14).
- Agent and protocol are designed in the WSL mode milestone after 1.0.0 (own ADR).

Consequences: small discipline costs now; no behavior change for local repositories; the WSL notice tells users why such repositories are slow.

## ADR-054 Remove Classic Dark

- Status: accepted; its limit to two themes is superseded by ADR-058 (the removal of the graph style tokens stays)
- Context: maintainer decision: Gitloom offers only Dark and Light (plus System, which picks one of them from the operating system).
- Decision: the theme "Classic Dark" (M11-01, M11-04) and its graph-only style tokens are removed: row tint, filled ref pills, the line from a pill to its node, ringed nodes, header column separators and panel shadows (`row_tint_alpha`, `ref_pill`/`PillStyle`, `ref_connector`, `column_separator`, `panel_shadow`, `node_style`/`NodeStyle`). The token `header_band` stays. A stored `"theme": "classic-dark"` in `settings.json` is read as Dark.
- Consequences: Dark and Light are unchanged pixel for pixel (snapshot comparison); new visual details still go into `ThemePalette` (ADR-048), with values for Dark and Light only.

## ADR-055 Custom diff and merge tools via git -c

- Status: accepted (fix after M15, finding #40, 2026-11-19)
- Context: Preferences → External tools only offered Git's configured tool and the tools `git difftool --tool-help` lists; an own program could not be chosen in Gitloom, and the "No diff tool" dialog sent users to a page where they could not choose anything.
- Decision: a diff or merge tool can be a command template (`ToolChoice::Command`) with `{local}`, `{remote}` and, for merging, `{base}` and `{merged}`. It is stored only in Gitloom's `settings.json` (global, no repository override) and never written to a Git config. It still runs through `git difftool` / `git mergetool`, handed over per call: `git -c difftool.gitloom-custom.cmd=<cmd> difftool --tool=gitloom-custom …` and `git -c mergetool.gitloom-custom.cmd=<cmd> -c mergetool.gitloom-custom.trustExitCode=false mergetool --tool=gitloom-custom …`. Git therefore keeps creating and removing the temporary files (commit files, parent against commit) and the merge result counts as resolved when the tool saved it; a tool closed without saving leaves the file conflicted (Git's question "Was the merge successful?" reads the closed stdin and gets no answer, so nothing waits). The template is split into words like the external editor command (Windows keeps backslashes); every word is single-quoted for Git's `sh`, placeholders become `"$LOCAL"` etc. (also inside a word, `--output={merged}`), and on Windows the program's backslashes become slashes (like ADR-021).
- Superseded in part by ADR-062 (M20): the presets and the order of the list below are replaced by the user's tool list; how a command runs stays as described here.
- Presets (each checked against the tool's documentation or Git's own tool definitions; only documented modes): VS Code and VSCodium `code --wait --diff {local} {remote}` / `code --wait --merge {remote} {local} {base} {merged}` (VS Code docs, merge conflicts); IntelliJ IDEA merge only, `idea merge {local} {remote} {base} {merged}` (JetBrains mergetool tutorial; `idea diff` is not documented to wait, and Git deletes the files when it returns); Zed diff only, `zed --wait --diff {local} {remote}` (Zed CLI reference; no merge mode); Meld `meld {local} {remote}` / `meld --output={merged} {local} {base} {remote}`, WinMerge `WinMergeU -u -e {local} {remote}` / `WinMergeU -u -e -dl Local -dr Remote {local} {remote} {merged}` and Beyond Compare `bcomp {local} {remote}` / `bcomp {local} {remote} {base} -mergeoutput={merged}` (Git's `mergetools/meld`, `winmerge`, `bc`). Sublime Text and Atom are not offered (no diff/merge mode). Programs come from PATH; a full path in the field turns the entry into "Custom".
- Order of the list: "Use Git config (…)", "None", presets, "Custom", then tools Git offers that no preset covers ("<name> (Git)"). The lists load without an open repository (`--tool-help` in a neutral folder).
- Consequences: settings files keep their version (the new variant is additive). Settings are not undo entries (ADR-043). A wrong command shows Git's error in plain text.
- Implementation note (fix/editor-launch-and-stash-diff, planning update 17, finding #57): a file of a stash opens in the diff tool with the sides of the internal diff (`DiffKind::Stash`), as `DiffTarget::Stash { id, part }`: Staged `<id>^1 <id>^2`, Unstaged `<id>^2 <id>`, Untracked the empty tree (`git mktree`, as for a root commit) and `<id>^3`. The diff header button, Ctrl+D and the file menus compute the target in one function (`menus::external_diff_target`); only an untracked file of the working tree has no previous version and stays disabled ("Not available for untracked files"). Before, the button was disabled for stashes while the file menu compared the stash commit with its first parent, so the Untracked part showed nothing and the Unstaged part showed the staged changes too.

## ADR-056 Details panel position, message modal and minimum sizes

- Status: accepted (fix after M15, findings #42–#45, 2026-11-19)
- Context: GitKraken can pin its commit details panel to the bottom of the window. In Gitloom the details panel scrolled as a whole, the commit message was edited inline in a box that also took 40 % of the panel, and the window had no minimum size, so panes could be dragged to widths where little was readable.
- Decision:
  - Position: `DetailsPanelPosition` (`Right` default, `Bottom`) is stored in `settings.json` (global, additive). It is switched by a status bar button left of the details panel toggle and by a palette action; there is no Preferences entry. The whole panel moves (commit details, staging, operation panels, stash details, multi-selection); diff, conflict view, file history and the rebase view stay in the center pane, above the panel when it is at the bottom. Each position keeps its own split ratio in the session. The position is a setting, not an undo entry (ADR-043); the button that changed it changes it back (ADR-044).
  - Staging at the bottom: Unstaged and Staged files side by side, the commit message and the Commit button across the full width, a draggable splitter between the lists and the message (ratio kept globally, bottom position only). Commit details stay stacked in both positions.
  - Commit details layout: the panel never scrolls; the file list sits in its own framed, scrolling area; the message box is at most max(20 % of the panel height, three lines) and scrolls inside.
  - Message editing: the button in the hash row opens a modal for reading and editing (ADR-051 conditions unchanged); where editing is not allowed the modal is read-only and names the reason. The inline editor is gone.
  - Minimum sizes: pane minimums are constants in one module (sidebar 180, center 480, details panel 280 px wide; at the bottom the graph keeps about 120 px and the panel its measured content height). The window minimum is derived from them (width 1000, height about 640, about 670 since finding #47, never above 1000×680 so that it fits 1366×768 with a task bar), fixed and independent of which panels are visible, scaled with the zoom and limited to the monitor where the windowing API allows it. Split ratios are clamped against the pixel minimums when the layout is built.
- Consequences: a layout test per position and per visibility combination; snapshots at the minimum size in both positions; modals need no special small-window mode (they stay within the window with their margin, content scrolls). The pinned position is only reachable from the status bar and the palette (deviation from GitKraken's header icon, see UX-PARITY).
- Implementation notes (2026-11-19): measured heights at 100 % zoom: window chrome (tab bar, toolbar, status bar) 104.5 px; details panel at the bottom at least 400.5 px (fixed rows 138.9, file lists 79.4 = header and two rows, commit message 137.6 = label, identity, summary and two description lines, two hint lines 44.6); staging at the right at least 487 px. Window minimum 1000 × 626. iced 0.14 offers `window::Settings::min_size` (used at start, 100 %), `window::set_min_size` and `window::monitor_size`; both work in logical pixels of the window's scale factor, which includes the zoom (`App::scale_factor`), so the minimum scales with the zoom without converting it; the minimum is set again after every zoom change and limited to the monitor size. The session does not store the window size (the window opens at 1400 × 860), so there is nothing to clamp at start. The pane grid's own drag bound is 120 px; the pixel minimums are applied by `Panes::clamped` when the layout is built (window resize, zoom, toggles, position) and while dragging.
- Amendment (2026-11-19, finding #47): the staging lists sit in the file frame of the commit details (border 1 px and 4 px padding inside, 10 px per list). Measured again: file lists at the bottom 89.4 px (details panel at the bottom at least 410.5 px); at the right the Unstaged header wraps its buttons below the title at the panel's minimum width (+20.9 px, counted for both lists because they share the room equally) and the detached HEAD hint wraps to two lines (+14.3 px), so staging at the right needs at least 548.8 px plus that line. The right position now decides the height: window minimum 1000 × 668 (below the 1000 × 680 bound). `staging_fits_at_the_window_minimum` checks that both lists show two whole rows inside their frames.

## ADR-057 Language mode per file (status bar and palette)

- Status: accepted (fix after M15, finding #49, 2026-11-19)
- Context: Syntax highlighting picks the syntax from the file extension, the file name or the first line (ADR-047). Files with an unknown extension that use a known format, such as Godot's `project.godot` (INI), stay plain. GitKraken's Syntax Highlighting preference is only an on/off switch; VS Code lets the user pick the language of a file from the status bar.
- Decision:
  - The status bar shows the language of the file in the center pane (diff in every view, blame, file history, conflict view) and opens the command palette in the mode "Select language" on click. The list has "Auto Detect" (shows what detection finds), "Plain Text" and every syntax of the bundled set; typing filters it; the current entry is marked. A palette action "Change language mode…" opens the same list.
  - The choice applies to one file path of one repository and to every view of that file in the tab. "Auto Detect" removes it. There is no list of mappings, no setting for file extensions and no Preferences page; extension-wide associations, built-in aliases and repository-wide sharing (Git config, `.gitattributes`) were considered and left out on purpose.
  - Storage: `session.json`, `language_overrides` (repository root → repository-relative path with `/` → syntax name). Unlike the hidden branches and collapsed folders, which are kept for closed repositories too, the entries live as long as the tab: they are written only for open repositories, so closing the tab drops them and nothing is left behind. A restart keeps them because the tabs are restored. A renamed or moved file loses its choice.
  - Engine: the override is an optional syntax name passed to `Progressive::new`, `run`, `content_id` (so the cache key changes with it) and the editor highlighter. An unknown name (for example after a `two-face` update) is ignored like no choice. "Plain Text" switches highlighting off for the file.
- Why: it solves the single-file case where detection fails without a configuration surface that never feels finished.
- Consequences: a choice is a view setting, not an undo entry (ADR-043); the way back is "Auto Detect" (ADR-044). It is not shared with other repositories, tabs or machines. The status bar item is a Gitloom extension (UX-PARITY).
- Implementation notes (2026-11-19):
  - Detected name: every highlighting task also computes what detection finds per file (`Source::detected`: extension, file name, shebang) and the result carries it (`DiffSides`, `ConflictHighlight`, `BlameHighlight`: `detected`, plus the `language` the result was made in). The status bar shows the chosen language (only names the bundled set knows), else that detected name; before the first result arrives, the name detection finds from the path alone. A diff takes the new side's name, or the old side's when the new one has none (a deleted script).
  - Stale results: jobs and results carry theme and language; a result whose language no longer matches the tab's choice for its path is dropped. A choice starts a new job in every view of the file (diff, file history diff and blame, conflict view); the new job replaces the old one, which stops it. The old colors stay until the first block of the new result arrives.
  - Restored tabs: the session is written after every update, also while restored tabs are still loading; their stored entries are kept aside until the repository is open (or the tab is closed), so they are not lost on the first save.
  - The item is hidden for binary files and while the file history shows no diff; "Change language mode…" is disabled with "Open a file first" there, and with "Turn on Syntax highlighting in Preferences → Editor" while highlighting is off.
  - The item has no hover background: the pin button it is modelled on has none either (muted, the text color on hover). It is at most 150 px wide (the 27-character "Semi-Colon Separated Values" is clipped); at the window minimum of 1000 px it fits with the branch label, the commit count, the version and the panel buttons (layout test).
  - In the list, "Auto Detect" shows the detected name and, when it is the current entry, "<name> · Current".

## ADR-058 Theme registry and built-in themes

- Status: accepted (M16 plan, 2026-11-19)
  - Superseded in part by ADR-060 (theme set, names and ids; themes as a sub-page of Appearance).
- Context: ADR-027 offered Dark and Light with one runtime palette. ADR-054 removed Classic Dark, a graph look built from style tokens, and kept two themes. The maintainer now wants a choice of color themes and, in M17, themes of their own, without bringing the graph style tokens back.
- Decision:
  - A theme is data: id, name, base (Dark or Light), `ThemePalette` and the name of an embedded syntect theme, kept in a registry. Themes are colors only. The style tokens removed by ADR-054 stay removed; the token `header_band` and future color tokens belong to the palette (ADR-048).
  - Ten built-in themes: Dark, Light (unchanged values), Dark+, Light+, Monokai, GitHub Dark, GitHub Light, Solarized Light, Warm Dark, Warm Light. The limit of ADR-054 to two themes no longer applies.
  - Ten main colors define a theme (background, surface, chrome, text, text muted, accent, border, success, warning, danger). `ThemePalette::derive` computes inset, hover, selected, header band, backdrop, node text and the diff emphasis colors from them. Dark and Light stay explicit; the new built-ins use `derive` plus overrides.
  - Git flow colors: production, hotfix, release, development and unknown have one color each; the feature colors are a list of 1–4. One entry means a fixed color for every feature branch, several are cycled as before. `git-graph` is unchanged: `lane_color` maps its four feature color ids to `features[i % len]`.
  - Each theme names one embedded `two-face` theme for syntax colors, replacing the Dark/Light pairing of ADR-047; engine, cache, limits and Gitloom's own diff backgrounds stay.
  - `settings.json`: `appearance.theme` is an id or `system`; `appearance.system_dark` and `appearance.system_light` name the themes System uses. Old values stay valid, `classic-dark` is read as `dark`, an unknown id means Dark with a visible note (ADR-044).
  - Names and values: hex values come from published palettes only where the license allows, with the sources in the third-party notices; the theme names go through the ADR-033 brand check.
- Why: one rendering path for every theme (ADR-048); nothing in a view depends on a specific theme.
- Consequences: views take colors only from the palette (a test checks it); every built-in is covered by contrast tests and a snapshot; a theme must bring its syntax pairing; adding a visual detail means adding a palette field with a value for every theme.
- Implementation notes (M16):
  - Access mechanism (M16-01): `crate::themes` keeps the registry, a process-wide `RwLock` list of `Arc<ThemeDef>`. The iced theme of a theme is `Theme::custom_with_fn` named by the theme id, with `is_dark` set from the base (not guessed from the background). `theme::palette(&Theme)` looks the name up in the registry and returns `Arc<ThemePalette>`; iced themes that are not in the registry (tests use `Theme::Dark` and `Theme::Light`) get the default palette of their brightness. Entries are replaced, not leaked: an old palette is freed when the last frame holding its `Arc` is gone. Style functions keep `fn(&Theme)`; helpers that take `&ThemePalette` get `&palette(theme)`.
  - Palette data (M16-02): `ThemePalette::flow` is `FlowColors` (production, hotfix, release, development, unknown and `FeatureColors`, one to four colors in a fixed array with a length, so the palette stays `Copy`). `FlowColors::get` maps the `git-graph` ids 4 … 7 to `features[(id - 4) % len]`. `ThemePalette::derive(MainColors, base)`: inset = surface mixed halfway with chrome; hover = surface mixed with text by 8 % (dark) or 10 % (light); selected = background mixed with accent by 25 % or 20 %; header band = surface; backdrop = black at 55 % or 35 %; diff emphasis = success and danger at 36 % or 24 % alpha; lanes and Git flow colors from the base's default theme; `with_graph` sets other lanes and Git flow colors and picks the node text (black or white, the better worst contrast on the lanes). `highlight::CodeTheme` wraps `two_face::theme::EmbeddedThemeName` (`Copy`, part of the cache key and of every job). The word diff emphasis colors travel in `EditorStyle` with the syntax theme, taken from the active theme's palette.
  - Settings (M16-03): `ThemeChoice` is `Theme(id)` or `System`, stored as one string (`classic-dark` reads as `dark`). An unknown mapped id falls back to the default theme of its slot (`light` for `system_light`), an unknown chosen id to `dark`; Preferences → Appearance names it. The askpass window gives iced no theme while the settings are unusable or the System mode is not known yet, so iced follows the operating system.
  - Syntax pairings (M16-04/05): each built-in uses the embedded theme closest to its model (color distance of keyword, string, number, type, function and control-flow scopes) that passes the contrast checks: Dark → OneHalfDark, Light → GitHub (unchanged), Dark+ → Nord, Light+ → Monokai Extended Light, Monokai → Monokai Extended, GitHub Dark → Coldark-Dark, GitHub Light → GitHub, Solarized Light → GitHub (the set's "Solarized (light)" fails the token check on Solarized's own background: yellow and green tokens stay below 3:1), Warm Dark → gruvbox-dark, Warm Light → gruvbox-light. The check (`themes::syntax_contrast`): the syntax theme's default foreground on `bg_graph` at least 4.5:1 and every non-blank token of a fixed Rust snippet without comments at least 3:1.
  - Sources (M16-04/05): Dark+, Light+ and Monokai from the VS Code color themes, GitHub Dark and GitHub Light from GitHub's Primer primitives, Solarized Light from Solarized (all MIT); Warm Dark and Warm Light are own values (warm neutrals, terracotta accent, no colors taken from other products); the license text is in `scripts/third-party/theme-palettes.md` and from there in the third-party notices. Muted text, status colors and some lanes are darkened or lightened where the contrast checks need it (e.g. Monokai's comment color is too dark for muted text; Solarized's green, yellow and accent are darkened for 4.5:1 on its panel, and its selection is a fixed blue-gray). Monokai's word diff emphasis is weaker (20 % and 26 %) than derived, so syntax colors stay readable on its bright green and pink.
  - Preferences (M16-06): the dark and light themes stand side by side under "Dark themes" and "Light themes", System below; with System, the lists "When the system is dark" / "… light" offer only themes of that base. The palette's "Set: Theme ›" lists the registry names and System. Colors check (M16-07): `theme::tests::views_use_no_hard_coded_colors` with a commented allow list (`theme.rs`, `themes.rs`, the syntect span conversion in `ui/diff.rs` and `ui/code_highlighter.rs`; test code skipped).

## ADR-059 Theme files and the theme editor

- Status: accepted (M17 plan, 2026-11-19)
  - Superseded in part by ADR-060 (theme set, names and ids; themes as a sub-page of Appearance).
- Context: With the registry of ADR-058 users can choose among ten themes. They also want their own and want to share them without a build or a plugin system.
- Decision:
  - One JSON file per user theme in `themes/` inside the config directory (`~/.config/gitloom/themes/`, `~/Library/Application Support/Gitloom/themes/`, `%APPDATA%\Gitloom\config\themes\`). The id is `user:<file stem>`.
  - Keys: `format` (1), `name`, `base` (`dark` or `light`), `syntax` (embedded theme name), `colors` (the ten main colors and optional `inset`, `hover`, `selected`, `header_band`, `backdrop`, `diff_added_emphasis`, `diff_removed_emphasis`), `lanes` (eight colors), `flow` (`production`, `hotfix`, `release`, `development`, `unknown`, `features` with 1–4 colors). Colors are `#RRGGBB` or `#RRGGBBAA`. Required: `name`, `base` and the ten main colors. Missing optional colors come from `derive`; missing `lanes`, `flow` and `syntax` come from the built-in theme `dark` or `light` of the same base. Unknown keys are ignored. The editor always writes the complete set.
  - A file that cannot be read or fails validation is not changed, not loaded and listed as invalid with the reason; the app never fails because of a theme file.
  - Editing: built-in themes are read only; "New theme" duplicates the selected theme. The editor has Save, Save and use, Revert and an unsaved-changes dialog. A button derives the secondary colors from the main colors on request; there is no automatic linking.
  - Preview: a panel drawn with the edited palette only; the editor controls keep the active theme, so a bad combination cannot lock the user out of Preferences. Contrast warnings never block saving.
  - Themes are settings, not undo entries (ADR-043). Revert, Delete and choosing another theme are the ways back (ADR-044).
- Why: plain files are easy to copy, version and share; derive-on-request avoids linked-value surprises; the separate preview keeps the settings usable whatever the colors are.
- Consequences: the format is a public contract from 1.0.0 on (`format` allows changes); theme file errors need user-readable reasons; the user guide documents the format.
- Implementation notes (M17):
  - Files (M17-01): `theme_file` parses, validates, fills gaps and writes (pure); `load_dir` reads `themes/` next to `settings.json` in the startup task, before the settings are applied, so a chosen user theme is there for the first frame. Errors name the key and the value ("colors.accent: '#12' is not a color (#RRGGBB)", "flow.features: 5 colors, 1 to 4 needed", "lanes: 3 colors, 8 needed", "format 2 is not supported"); a BOM is skipped; files that are not UTF-8 are invalid. `lanes` must hold eight colors when present; a missing or unknown `format` is read as 1 or refused. Colors are written as `#rrggbb` (`#rrggbbaa` when not opaque); `load(save(theme)) == theme` holds for every theme read from a file (derived values are rounded to bytes on the first save). Node text is not stored: it is chosen from the lanes (black or white), so a copy of Dark or Light shows the initials in the color that reads better on its lanes, which can differ from the built-in's fixed white. `themes::set_user_themes` replaces all `user:` entries at once (built-in ids cannot be taken); the App keeps the full list including invalid files (`App::theme_files`).
  - Themes category (M17-02): file actions are `theme_file::Op` values run by `theme_file::apply` in a background task, which reads the folder again; the result names the theme to select, a rename (settings that name the old id follow: `theme`, `system_dark`, `system_light`) and an import collision (dialog Cancel / Keep both / Replace). Deleting a theme that is in use keeps its id in the settings, so Preferences → Appearance shows the fallback note until another theme is chosen. Export writes the complete file of the selected theme (built-ins too). Rename… and Delete… stay visible but disabled for built-ins.
  - Editor (M17-03): `theme_editor::Editor` (pure) holds the saved and the edited `ThemeData`, the typed hex texts (an invalid one is kept and marked, the color stays) and the open picker; the picker is RGB(A) sliders, no new dependency. Derive copies only inset, hover, selected, header band, backdrop and the emphasis colors from `ThemePalette::derive`; after a main color changed a hint offers it. Lane edits recompute the node text. Save writes through `theme_file::Op::Save`; the registry entry is replaced, so the window repaints when the active theme was saved.
  - Preview (M17-04): `ui::theme_preview` draws static sample content (graph rows with ref pills and lane and Git flow colors, hover and selected rows, a diff with emphasis and syntax colors, panel, buttons, text and status colors) inside `iced::widget::themer` with the iced theme of the registry's preview entry (`themes::PREVIEW_ID`, never listed); the App replaces that entry after each update that changed the edited theme and clears it when the editor closes. `theme_editor::warnings` implements the warning rules; they are listed under the preview and never block saving.

## ADR-060 Theme set revision and themes under Appearance

- Status: accepted (M18 plan, 2026-11-20)
- Context: ADR-058 introduced ten built-in themes with names of other products (Dark+, Light+, GitHub Dark, GitHub Light, Solarized Light). Dark and Dark+ were close to each other, and the Dark+ syntax pairing (Nord) was weak because `two-face` no longer ships a Visual Studio Dark+ theme. ADR-059 put the theme list and editor in a category of their own although themes are a cosmetic setting.
- Decision:
  - The set becomes Dusk, Studio Dark, Monokai, Midnight, Warm Dark (dark) and Light, Studio Light, Sepia, Daylight, Warm Light (light). Dusk replaces Dark and is the default dark theme; its colors follow the Ayu Mirage theme as the Zed editor shows it. Studio Dark keeps the UI colors of Dark+; Midnight, Studio Light, Sepia and Daylight are renames. Theme names carry no other product's name; provenance is kept in the notices.
  - Ids change with the names (`dusk`, `studio-dark`, `midnight`, `studio-light`, `sepia`, `daylight`). Old ids are read through an alias table in `settings.json` and never written again.
  - Two syntax themes of our own (`.tmTheme`, embedded): Studio Dark (translated from the VS Code Dark+ themes, MIT) and Dusk (Ayu scope structure, Zed hex values). Custom syntax token colors by users stay out of scope. Semantic highlighting is not available; grammar scopes only.
  - Themes are a sub-page of Preferences → Appearance ("Manage themes…") in the same window; the category "Themes" is removed. Palette action and settings search open the sub-page directly.
- Why: fewer near-duplicates, no brand names, a real Dark+ syntax look, and a settings sidebar that keeps cosmetic options in one place without a second modal.
- Consequences: ids and names in `settings.json` need the alias table for good; ADR-058's list of themes and ADR-059's "Themes category" are superseded in these points; the hex sources and licenses of the new syntax themes belong in the notices.
- Implementation notes (M18):
  - Ids (M18-01): `themes::canonical_id` holds the alias table (`dark` and `classic-dark` → `dusk`, `dark-plus` → `studio-dark`, `github-dark` → `midnight`, `light-plus` → `studio-light`, `solarized-light` → `sepia`, `github-light` → `daylight`); `ThemeChoice::parse` and `system_dark` / `system_light` read through it, so the askpass window reads old files the same way.
  - Syntax themes (M18-02): `highlight::CodeTheme` is `Embedded(two-face name)` or `Own(OwnTheme)`; the two `.tmTheme` files are embedded with `include_str!` and parsed once by syntect (`plist-load` feature, which brings the `plist` crate; pinned to 1.10.3 because 1.10.4 was younger than 14 days). The start-up task loads them; a file that does not parse falls back to a two-face theme (Dusk: OneHalfDark, Studio Dark: Nord) and the unit tests fail. Studio Dark takes the rules of `dark_vs.json` and `dark_plus.json` in their order, plus four rules for scopes that the Sublime grammars of two-face name differently from VS Code's grammars, with the colors VS Code shows for these tokens: `variable.function` (calls) `#dcdcaa`, C# `storage.type.cs` and `storage.type.variable.cs` (`int`, `string`, `var`) `#569cd6`, `variable.annotation` (C# attributes) `#4ec9b0`, `keyword.control.import` (`using`) `#c586c0`. Dusk follows the Ayu rule list with the Zed values; mapping choices: members and properties, attributes, tags and constructors `#72cffe`; language variables (`this`) `#dfbfff`; library functions like functions `#ffd173`; `int`/`string` (`storage.type.cs`) as types `#73cfff`; doc comments and escapes `#9b9b99`; separators and punctuation `#b4b3ae`; markup inserted/changed/deleted in Dusk's success, accent and danger colors. Dusk colors keywords and control keywords alike, as Ayu Mirage does. No rule needed a contrast correction (comments are outside the check, as in ADR-058).
  - Palettes (M18-03): `theme::DARK` is Dusk now. Contrast corrections: muted text `#b9b9b8`, hover `#464a53`, selected `#51545b`, diff word emphasis 20 / 26 %. Start buttons cap the accent alpha per palette at the highest value (in 1 % steps, at least 10 %) that keeps the text at 4.5:1, so a light accent such as Dusk's `#72cffe` stays as in the model (Dusk: 25 / 29 / 29 %); every other built-in keeps 25 / 35 / 45 %.
  - Tab switch (M18-06, planning update 14, finding #52): every change of the active tab goes through `App::set_active`, which calls `RepoView::leave` on the tab that is left: diff (all modes), blame and file history return to the graph like their Close button (the right panel's file selection is kept, as Close keeps it). The conflict view closes too unless it holds picks or a hand edit not written yet (ADR-044: no data loss); the interactive rebase panel is a running operation and stays. Closing a tab only corrects the index. View state only, no undo entry (ADR-043).

## ADR-061 Files of a commit open as read-only copies

- Status: accepted (M19 plan, 2026-11-24)
- Context: "Open in external editor" always opened the file in the working tree, whichever commit the user had selected (finding #53). For a file of a commit on a branch that is not checked out, nothing opened and the error reached only the status bar; for a file that exists in the working tree, the editor showed today's content instead of the commit's.
- Decision:
  - A file that belongs to a commit (commit details, file history entry) opens in the state of that commit. Editors take a path, not content (standard input is rare and has no file name), so Gitloom writes the content to a read-only copy `<temp>/gitloom-view/<commit id, 12 characters>/<repo path>` and passes its path as `{path}`. File name and folders are kept for syntax highlighting. The content is read through the backend like a checkout would write it (line endings and other filters).
  - Exception: if the commit is the checked-out commit (HEAD) and the working tree file has exactly its content, the real file opens (editable). Older commits always get a copy.
  - A file deleted in the commit opens as it was in the first parent. A file history entry opens the version of its commit under its own path.
  - The Unstaged and Staged lists keep opening the working tree file.
  - A copy is announced by an info toast; copies older than 24 hours are deleted at start-up (best effort).
  - Submodule entries, folders and paths that cannot be written safely on the system are refused with a reason (ADR-044).
- Why: the user expects the state of the commit they are looking at; a copy works with every editor and every custom command; read-only avoids the belief that edits reach the repository; an exception for HEAD keeps the common "tweak the file of the last commit" flow.
- Consequences: nothing in the repository changes, so there is no undo entry; it is listed under "Cannot be undone" in the user guide (ADR-043). Reading goes through the backend and writing through one module, so a later repository location (WSL, SSH; ADR-053) can read the blob remotely and still write the copy locally. Whether a working tree file exists or equals the commit's file is decided in a background task, never when a menu is built.
- Implementation notes (M19):
  - Reading (M19-01): `git_core::file_at_commit` (`git ls-tree` with literal pathspecs to tell files, folders and submodules apart without their objects, then `cat-file --filters --path`), `commit_id` for the first parent. Copies are written by `app::history_copy` only; the folder name is `identity::VIEW_DIR`; copies of a deleted file are keyed by the parent's id, whose content they hold. The start-up cleanup (24 hours, real app only) also removes emptied folders.
  - Resolution (M19-02): `app::open_file::resolve` runs in the launch task (HEAD check and working tree comparison there, never when a menu is built). Refusals are titled "Could not open <file name>".
  - Failures (M19-03, ADR-044 amendment): every launch reports through `Message::LaunchFinished` and `launch_toast`: info for notices, warning for refusals (with "Open Preferences" for a missing editor or terminal), error with "Details" when a program does not start or preparing fails. Toast kinds in use: Error (failed, stays), Warning (refused or a start-up file reset, stays), Info (copy notice, missing file location, 6 s), Success (unchanged). Refusals use the title "Not possible right now" unless the action names itself ("Cannot commit", "Cannot squash", …). A disabled palette entry run with Enter shows its reason. `App::menu` gives every disabled context menu entry without a reason the Git or operation reason; a test opens every context menu with Git available, missing and during a merge or rebase. The status bar keeps confirmations, harmless no-ops ("Already on …", "No stash to pop"), queued operations and "Cancelled"; the full list is in the M19-03 note. Identical toasts (kind, title, text) replace each other.
- Implementation notes (fix/stash-files-in-editor, planning update 16, finding #55): files of a stash open by the part they are listed in, as the right side of the diff the user sees: Untracked from the third parent (`<stash>^3`), Staged from the second (`^2`, the index), Unstaged from the stash commit itself (the working tree), files deleted in a part from the first parent (`^1`). A stash file is always a copy (the HEAD exception does not apply). Copies live in `gitloom-view/<stash id, 12 characters>/<part>/<path>`. The part travels with the click, because a file can be in Staged and Unstaged at once. Messages name the stash and its short id as shown in the details ("as of stash a6d3d38"), never "commit" and never the id of a parent: a message names what the interface shows.

## ADR-062 Tool list instead of presets

- Status: accepted (M20 plan, planning update 18, 2026-11-25)
- Context: finding #56 (VS Code as external editor did not start on Windows) led to the maintainer's request: fewer predefined editors to avoid errors, VS Code stays, everything else is custom, any number of custom entries, the list is built by the user. Predefined commands for tools that are not installed or not documented for a mode (Zed `--diff`, IntelliJ `diff`) were a source of errors.
- Decision:
  - Preferences → External tools holds a list of tools: `ToolEntry { id, name, open, diff, merge }` in `tools.entries` of `settings.json`. `open` is an editor command with `{path}` (appended when missing); `diff` needs `{local}` and `{remote}`; `merge` needs `{merged}` and may use `{local}`, `{remote}`, `{base}`. An empty command means "not for this purpose". Commands are split into words like the terminal command and run as before: the editor through `launch::editor`, diff and merge through `git difftool` / `git mergetool` with `-c …cmd=` (ADR-055).
  - Names are free text, unique (case-insensitive) and not empty; ids are stable and never shown (`vscode` for the built-in entry, `tool-<n>` for the others), so renaming keeps the selections.
  - A fresh installation has one entry, VS Code (`code {path}`, `code --wait --diff {local} {remote}`, `code --wait --merge {remote} {local} {base} {merged}`); nothing is pre-selected (editor None, diff and merge "Use Git config"). A missing `entries` key means this default list; a stored list, also an empty one, is kept, so a deleted VS Code stays deleted. "Restore VS Code" adds it at the top or resets it in place and touches nothing else.
  - Selections: `tools.editor` is an entry id or none; `tools.diff_tool` / `tools.merge_tool` are `ToolChoice` with `GitConfig`, `Tool(name)`, `None` and `Entry(id)`. A selection that points to a missing entry or to an entry without a valid command for that purpose acts as "None"; the stored id stays.
  - Pickers: editor "None" and every entry with a valid open command; diff and merge "Use Git config (…)", "None", every entry with a valid command for that purpose, then every tool Git offers as "<name> (Git)" (never `gitloom-custom`). Entries keep the order of the list. An entry with a name problem is not offered anywhere; a command problem keeps it out of that purpose only.
  - "Manage tools…" is a sub-page of External tools (title "Tools", "← External tools", Esc one level up) with New tool, Duplicate, Delete (asks, names where the entry is used; those selections become "None") and Restore VS Code; validation shows under the field, never as a dialog, and marks the entry in the list.
  - The repository override (`gitloom.externalEditor`) stays a command text in the repository's Git config; the picker offers "Use global setting" and the entries with an open command and stores the chosen entry's command; a stored command without an entry shows as "<program> (not in the list)" and keeps working.
  - Labels ("Waiting for <name>…", the toolbar tooltip, "Could not start <name>") use the entry's name, for a repository command without an entry the program's file name.
- Why: the user decides which tools exist and with which commands; Gitloom ships no command it cannot vouch for on the user's system. GitKraken offers a few editors and a custom path; the list is a deliberate deviation (UX-PARITY), no GitKraken check needed.
- Consequences: no migration (the maintainer is the only user): the old fields `tools.editor_command` and `{"command": …}` selections are dropped; such a settings file loads without the "damaged settings" reset (unknown keys are ignored, an old command selection reads as "Use Git config"), everything else is kept, and the settings `VERSION` stays 1. ADR-055 stays valid for how commands run; its list of presets is superseded. The tool list is a setting, not an undo entry (ADR-043); "Restore VS Code" is the way back for the built-in entry (ADR-044). Known limitation: a tool that returns before the user closes it (a launcher handing over to a running instance) makes `git difftool` delete its temporary files; the user guide says so.

## ADR-063 Graph column widths per repository
- Context: widths were one global setting (M11-02). A Graph column narrowed in one repository hid the lanes of another one (maintainer finding #63, 2026-12-08).
- Decision: widths of Branch/Tag, Graph, Commit message and Author are stored per repository root in `session.json` and survive closing the tab. A repository without stored widths uses the defaults (Graph as wide as its lanes). Dragging, double click and "Reset column widths" change only that repository. Showing or hiding Author, Date and SHA stays global. The former global widths are not migrated.
- Rejected: starting a new repository with the last used widths (reproduces the problem); storing the widths in the Git config (view state, not a repository option).

## ADR-064 Context menu look
- Context: ref names stood as plain text inside long menu labels ("Merge origin/feature/x into develop"), and nothing set the main or the dangerous entries apart (maintainer finding #64, 2026-12-18). The first version (pills everywhere, icons on the right) looked too busy to the maintainer, so the name style became a choice (amendment, same day).
- Decision:
  - Names in context menus are a global setting (Preferences → Appearance, default Colored): Plain (as before, part of the plain label), Colored (bold, in the lane color of the ref's commit, no frame) or Pills (frame and 25 % fill in the lane color, like the graph). Without a lane the color of the ref kind is used; tags stay yellow. Colored mixes the color towards the text color until it has 3:1 contrast on the menu and on the highlighted row.
  - Graph pills use the lane color too, whatever the setting.
  - Icons are always on, in a fixed column on the left (a visual anchor; labels stay aligned, shortcuts stand alone on the right). Ref and commit menus: checkout, merge, rebase, fast-forward, cherry-pick, revert, reset, delete, stash pop and drop. File menus: stage, unstage, discard, open in external editor, open in external diff tool, file blame, file history, open file location, with the icons these actions already have elsewhere in the app. Copy and ignore entries have none; header, submodule and column menus are unchanged.
  - Reset, delete, drop stash and discard are always drawn in the danger color.
  - While a menu is open, the shortcut it shows for an entry runs that entry on the menu's own target (not on the selection); a disabled entry shows its reason (ADR-044).
  - Pure presentation and key handling: no new Git calls, no undo entries.
- Rejected: icons on every entry (noise); Windows-style underlined mnemonics (more visual noise, letters collide, pills break the underline); coloring pills by ref kind only (menu and graph would differ from the lanes); type-ahead (possible later).
- Implementation notes: `settings.appearance.menu_ref_style` (`plain`, `colored`, `pills`; missing or unknown: `colored`); a menu keeps the style it was opened with (`ContextMenu::ref_style`), Plain drops the rich label parts so the plain label is drawn. Colored names are semibold 13 px and measured in that font; the color is mixed in steps of 5 % (`theme::menu_ref_color`); of the built-in themes Dusk (Git flow "unknown" color), Monokai (two lanes, several Git flow colors), Light (two lanes) and Sepia (one lane, Git flow release) need it. The pill fill (25 %) is lowered per color in steps of 1 % where the text would drop below 4.5:1 on the graph or menu background; only Dusk needs it. The icon column is a 16 px slot plus an 8 px gap; check marks use it too, and no menu mixes check marks and icons (test). Stage and unstage use the plus and minus icons (the file list's hover buttons are text only, so the icons of "Stage all"/zoom are used). Shown shortcuts are `MenuShortcut::Action` (the first registry chord of the action); key presses reach the app as `Message::KeyPressed` with the key, and an open menu is asked before the global action runs, so it never runs as well. The bulk delete of a multi-selection ("Delete N branches…") counts as a delete (trash icon, danger). "Finish feature x" of the Git flow entries and remote names (tag push/delete) stay plain text: they are not full ref names.

## ADR-065 HEAD highlight in the graph
- Context: the checked-out branch was hard to find in the graph: only an 11 px check mark in its pill set it apart, and its node looked like every other commit (maintainer finding #65, 2026-12-18).
- Decision (replaces the first bullet of 2026-12-18, see amendment):
  - The HEAD commit's node gets a halo: a ring in the lane color, as wide as the branch lines (`LINE_WIDTH`), with a 2.5 px gap, around commit nodes (initials or avatar), merge points and the commit of a detached HEAD. Never around stash nodes or the WIP row. The ring color is mixed towards the text color until it has 3:1 contrast on the graph background and on the selected or hovered row.
  - The pill of the checked-out branch keeps its normal look: outline, light fill, check mark.
  - Graph and previews only: context menus keep their style (ADR-064). No setting, no new theme colors.
- Amendment 2026-12-18 (same day, after testing): the solid, bold HEAD pill was dropped again (maintainer: not wanted; the halo alone marks HEAD), and the halo was thinned from 2 px to the width of the branch lines (it looked thicker than the line it belongs to). Rejected additionally: a solid pill for HEAD.
- Rejected: a row tint or accent bar for HEAD (collides with the tint of the focused row); a ring in the text color (hides the lane color, which is information); a border directly on the node (the lane color disappears into the node); bold alone (hardly visible at 12 px); a solid pill for HEAD.
- Implementation notes: `GraphCell` row flag `head` (`graph::has_halo`); the halo is stroked with `LINE_WIDTH` (`halo_stroke`, the same constant as the branch lines, 1.5 px) and lies `HALO_GAP` (2.5 px) outside the outer edge of the drawn node: ring middle 12.25 px around an initials node (9 + 2.5 + 0.75), 14 px around an avatar (ring 10 + 0.75, + 2.5 + 0.75; outer edge 14.75 px, inside half the 30 px row) and 7.75 px around a merge point (4.5 + 2.5 + 0.75). The halo is not drawn where the node itself is not (overflow slot of a narrow Graph column). The ring color reuses the stepwise mix of the Colored menu names (`theme::readable_mix`, `theme::head_halo_color`); of the four checked themes Dusk (Git flow "unknown"), Light (three lanes, Git flow hotfix) and Sepia (four lanes, five Git flow colors) need it; the theme editor warns when a halo stays below 3:1. The Graph canvas spans its whole column (the 4 px right padding is gone, nothing was drawn there), so the halo of the last lane and of the overflow slot always fits the cell; a halo that would not fit is left out, never cut. The theme preview shows a halo node.

## ADR-066 Avoid crossing lines in the Git flow layout
- Context: lanes are assigned in one pass from top to bottom, always the lowest free lane of the group, without knowing how long a lane stays open. Long-lived lanes end up inside, and short branches opened later have to run outside them, so the horizontal fork and merge arcs of the short branches cross the long lanes (maintainer finding #66, 2026-12-18).
- Decision:
  - New per-repository option "Avoid crossing lines" (`gitloom.flowAvoidCrossings`, default on). It only has an effect while the Gitflow layout is on; otherwise its entries are disabled with the reason "Requires the Gitflow layout". The default layout is not changed.
  - With the option on, `git-graph` assigns lanes inside a group with lookahead: the row where a lane ends (its parent's row in the order) is known when the lane opens, and lanes that stay open longer lie further out than lanes that end sooner, so the fork and merge arcs of short branches do not cross longer lanes.
  - Lanes stay stable: no sideways shifting (ADR-010), group ranges and colors are unchanged. The result is never worse than the plain allocation: same edges, not more crossings.
- Rejected: lane shifts at fork rows (breaks ADR-010, needs a new segment kind and renderer work); the option for the default layout (it stays as GitKraken draws it); always on in the Gitflow layout (no way back to the compact layout).
- Implementation notes:
  - `LayoutOptions::avoid_crossings` (default false); the app sets it only while the Gitflow layout is on and the option is on. `git_graph::crossings(&Layout)` counts every `IntoNode`/`FromNode` segment once per `Through` lane strictly between its two ends.
  - The lookahead works on whole lane lifetimes ("chains"): the normal pass records, for every lane it opens, its first and last half row, the node it opens from (merge) and the node it ends in (fork point). Then every group is laid out again: each chain hangs below the chain it forks from (its anchor, same group, opened earlier); depth first from the anchors, children shortest first, each chain takes the lowest lane of its group that is free for its whole life (lanes without any edge to another lane, the trunk, come first in their default order). Which edges share a lane does not change, so every edge and every color stays; a chain keeps one column for its whole life (ADR-010).
  - The new lanes are kept only where they have strictly fewer crossings than the plain allocation; when the plain allocation has no crossing at all, the plain layout is returned unchanged. The decision is made per section: the chains of a group that overlap in time, directly or through other chains of the group. Sections of a group never share a row, and a crossing depends only on the order inside the section of the crossed lane (crossings over other groups' lanes do not change), so every section keeps the better of the two orders on its own (both counted on the chains, `O(n log lanes)`). Amendment 2026-12-18 (maintainer screenshot): the first version decided once for the whole history, so a single part where the new order was worse kept the old crossings everywhere (515 of 1500 random histories). A group with a fixed range that would need more lanes keeps its default allocation, so group ranges never change; only the last (unhinted, open) group can grow.
  - Nodes may sit in a lane other than the lowest incoming one (as with lane hints); `verify_any_incoming` checks these layouts.
  - Measured: case A (two long lanes, three short branches) 12 → 0 crossings, case B (long lane, 4-commit branch) 2 → 0, both with and without lane hints. 1500 random histories (1–80 commits, 0–4 groups, some with WIP): crossings 57 672 → 46 298 (−20 %; −14 % with one decision for the whole history), summed width 13 645 → 13 763 lanes (+0.9 %). The maintainer's screenshot (two feature branches ending in the same fork commit, the later one outside): 1 → 0, also with a newer part on top where the new order alone is worse (test `each_section_keeps_its_better_order`). 100 000 random commits: width unchanged (31 lanes without groups, 59 with four groups).
  - Time (release, 100 000 commits, `docs/PERFORMANCE.md`): generated Git flow history 11.6 → 14.1 ms (no crossings, reordering skipped); random history with four groups 55 → 155 ms (2.8×), without groups 18 → 68–78 ms (≈ 4×). The layout runs in the background (snapshot load, layout switch), never on the UI thread.

## ADR-067 Ref menu order and ref overflow
- Context: Checkout, the entry used most, sat in the second group of the ref menus, after merge, rebase and fast-forward (GitKraken's order, kept by M13-06), so the maintainer had to look for it every time (finding #67). A graph row with several refs showed the first pill and "+N" with a text tooltip; the hidden refs had no context menu, no double click and no drag, and could only be checked out from the left panel (finding #68, maintainer screenshot: `develop` and `origin/claude/magical-johnson-8m1sl1` on one commit; 2026-12-18).
- Decision:
  - Ref menus (local branch, remote branch, tag; graph pill and left panel share one builder per kind) start with the navigation group: Checkout (if any), Create branch here. Then, separated as before: Pull/Push/upstream (local branch) or Push `<tag>` (tag); fast-forward, merge, rebase (for a remote branch "Fast-forward `<local>` to `origin/<local>`" first); Reset `<head>` to this commit… together with Rename/Delete (the destructive group); copy; Hide/Solo; Create tag here. The checked-out branch keeps having no Checkout entry; its menu starts with Create branch here. A tag has no Checkout entry (none before either); its menu starts with Create branch here. Disabled entries keep their place and reason (ADR-044); icons, danger tone, shortcuts and name style (ADR-064) are unchanged. Commit, stash, remote and file menus are not changed.
  - Hover-expand: hovering the Branch/Tag cell of a row with more than one label opens an overlay with all labels of the row (first included, same order) as full pills one below the other, in the graph look (lane color, HEAD check, cloud icon of combined pills with its tooltip). Each pill acts like a graph pill: double click checks out (remote: tracking branch, or the existing local branch of that name), right click opens the menu of exactly that ref, drag starts a branch drag; tags have their menu. The overlay lies directly below the cell (above it when there is not enough room below but more above), over the rows below, never changes the row height, may be wider than the column and stops at the window edges; at most 320 px high, more labels scroll. It stays open while the pointer is over the cell or the overlay (they touch, no gap) and closes when the pointer leaves both, on Esc, when the graph scrolls, when another row is selected, when a context menu opens and when a branch drag starts. A click on "+N" pins it until a click outside the cell and overlay or Esc (a second click on "+N" unpins it; a pinned overlay ignores hovering other rows). The text tooltip of "+N" is gone. Rows with one label are unchanged; the cell keeps showing the first pill and "+N", and the column width calculation is unchanged.
- Why: the most used entry first without mixing kinds of actions in one group (the group concept of the menus stays); the hidden refs get the same actions as every visible pill, without an extra click when hovering (GitKraken expands on hover), and with a click for unsteady hands.
- Rejected: moving only the Checkout entry to the top (mixes navigation and integration in one group); keeping GitKraken's order; a click popup as the main way (one click more); an overlay that covers the cell (the "+N" could no longer be clicked to pin it).
- Implementation notes: `menus::create_branch_entry`, `menus::ref_reset_entry` replace `commit_entries`. State `RepoView::ref_overflow` (`ref_overflow::RefOverflow { commit, pinned }`), a pure state machine (`ref_overflow::apply`, `after_selection`) driven by `Message::RefOverflow(OverflowEvent::{Hover, PinToggled, ClickedOutside})`; `App::sync_ref_overflow` closes it after a context menu, a drag, a selection change or a tab switch; `close_topmost_overlay` (Esc) and `GraphScrolled` with a new offset close it too. Widget `ui::ref_overflow` wraps the cell: closed, it reports the pointer entering the cell; open, its iced overlay (window coordinates, `place`) holds the pill list and reports the pointer leaving cell and overlay and clicks outside, without capturing them. While the pointer is over the overlay the rows below do not see it (no hover, no click selects them). "+N" is a `mouse_area` that captures its click, so it does not select the row.
