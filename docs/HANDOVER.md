# Handover

Hand-off from the planning phase (claude.ai chat with the maintainer) to implementation (Claude Code). Update the "Current state" and "Open questions" sections whenever a milestone ends or something important changes.

## How we work

| Who | Where | What |
|---|---|---|
| Maintainer + Claude (chat) | claude.ai | Product decisions, roadmap, detailed milestone plans |
| Claude Code | this repo | Implementation of milestone tasks, tests, docs updates |

- The milestone files under `docs/milestones/` are the contract. Claude Code implements them task by task and does not change scope on its own.
- Questions or plan problems found during implementation go to "Open questions" below and are raised with the maintainer.
- Maintainer communication: German, short, bullet points. Repository content: English only.

## Product summary

- Open-source GitKraken alternative: same layout, same interactions, same shortcuts, without subscription and without the bloat of recent versions.
- Cross-platform (Windows, macOS, Linux), native Rust, no webview.
- Read via gitoxide; write via the `git` CLI (from M2).
- Details: `docs/ROADMAP.md`, `docs/DECISIONS.md`, `docs/UX-PARITY.md`.

## Current state (single release line to 1.0.0, ADR-042; M20 done, final check next, 2026-11-25)

- All planned milestones are done (M20 from planning update 18). Next: the maintainer's final check (whole `docs/RELEASE-CHECKLIST.md`, sections 1 … 8 including 7 … 7w), then 1.0.0 (M6-15) on request.
- M20 (2026-11-25, on `develop`): done. Tool list instead of presets (ADR-062, planning update 18): Preferences → External tools picks the external editor, diff and merge tool from a list the user builds under "Manage tools…" (sub-page "Tools": New tool, Duplicate, Delete with a question naming where the tool is used, Restore VS Code, validation under the fields and a marker in the list); a fresh installation lists only VS Code and selects nothing; a stored list (also empty) is kept; settings from before M20 load without their tool choices (no migration); the repository override picks an entry and stores its command ("<program> (not in the list)" for others); labels and the start failure toast name the entry; `EditorPreset`, `ToolPreset`, `ToolPick` removed. Checklist 7t. Deviation: the pickers and the removal of the global presets moved from M20-02/03 into M20-01 (notes in the milestone file).
- Finding #60 (maintainer's planning update 20 / "Fund #59", renumbered to planning update 21 and finding #60 because those numbers were already used by the left panel selection fix; branch `fix/not-a-repo-recovery`, on `develop`): "Not a Git repository" is no longer a dead end (ADR-044). Next to "Retry" the message offers "Initialize repository here…" (the init dialog with name and folder set to exactly the folder; `InitOptions::existing_folder` keeps its files and writes README/`.gitignore` only where none exist; the repository opens in the same tab); `git_core::locate::enclosing_repository` searches in the background from the folder up to the drive root (`.git` folder or file; lexical walk, at most 256 folders) and adds "Repository found in <path>" with a primary "Open <name>" (same tab, or focus of the tab that already has it; never automatic). Deviation: only a working tree root opens now (`GixBackend::open_root`): a subfolder shows this message instead of opening its repository silently (M1 behavior), otherwise the subfolder case of the plan could not occur. Missing or unreadable folders (new `Error::Unreadable`) and dubious ownership keep their own messages. Checklist 7w.
- Finding #59 (planning update 20, branch `fix/ref-selection-click`, on `develop`, tested and approved by the maintainer): a click on a branch or tag row in the left panel selects it visibly and jumps in one state (Explorer model); Ctrl+click adding a row jumps to it, removing one does not; Shift+click jumps to the clicked row; selected rows get their own fill from `theme::ref_selection_fills` (a neutral step beyond `bg_hover`, an accent tint where the theme has no room, Dusk; text at 4.5:1 idle and hovered; no new palette field), the checked-out branch keeps its check. Esc still clears a selection of two or more rows (M12-11, unchanged). Checklist 7v.
- Finding #58 (planning update 19, branch `fix/edit-exclusive-commits`, on `develop`): message and author of a commit can only be changed when no other local branch and no tag contains it (`EditBlock::SharedWith`, ADR-051 amendment); the notes "<ref> keeps the old commit" are gone; a stash whose base commit is no longer in the history is drawn without a line. Checklist 7u.
- M19 (2026-11-24, on `develop`): done. History files and visible failures (ADR-061, ADR-044 amendment; findings #53, #54): files of a commit and file history entries open in the external editor as they are in that commit (read-only copy in `<temp>/gitloom-view/<commit 12>/<path>`, real file for an unchanged file of HEAD, deleted files from the first parent, cleanup of copies older than a day at start-up); every launch reports through `LaunchFinished` as a toast; refusals are warning toasts and failures error toasts instead of status bar text (classification in the M19-03 note); identical toasts replace each other; every disabled context menu entry names its reason (test over all menus with Git available, missing and during an operation).
- Findings #56, #57 (planning update 17, branch `fix/editor-launch-and-stash-diff`, on `develop`): on Windows a program name without an extension is looked up with the `PATHEXT` extensions only (VS Code's `code` shell script was picked instead of `code.cmd`), os error 193 has its own plain reason (ADR-044 note); files of a stash open in the external diff tool from the button, Ctrl+D and the file menu with the internal diff's sides (`DiffTarget::Stash`, ADR-055 note). Checklist 7s.
- Finding #55 (planning update 16, branch `fix/stash-files-in-editor`, on `develop`): files of a stash open in the external editor by their part (Untracked from `^3`, Staged from `^2`, Unstaged from the stash commit) as read-only copies; messages say "stash <hash>" (ADR-061 note). Checklist 7r.
- M18 (2026-11-20, on `develop`): done. Theme revision (ADR-060): Dusk (Ayu Mirage as Zed shows it) replaces Dark as the default dark theme, Studio Dark keeps the Dark+ UI colors; Midnight, Studio Light, Sepia and Daylight replace names of other products; old ids read through an alias table and are written as the new ids (askpass too); two embedded `.tmTheme` syntax themes (Studio Dark translated from VS Code's Dark+, Dusk with Ayu's rule structure and Zed's values; syntect `plist-load`, `plist` 1.10.3); start buttons cap the accent alpha for light accents; themes are a sub-page of Appearance ("Manage themes…", "← Appearance", Esc one level up); switching tabs closes diff, blame and file history (M18-06, finding #52). Checklist 7q. Windows clippy could not run locally (no mingw); the Windows CI job covers it.
- M17 (2026-11-19, on `develop`): done. Theme editor (ADR-059): theme files (JSON in `themes/`, validation with readable reasons, gaps derived), Preferences → Themes (list with lock icons and invalid files, New theme, Edit, Rename, Delete, Import with Replace / Keep both, Export, Open folder, "Edit themes…"), editor (hex fields, RGB(A) sliders, Derive, feature list 1–4, syntax theme, Save / Save and use / Revert / Discard changes?), preview drawn with the edited theme only and contrast warnings. Checklist 7p. After M17: the maintainer's final check (whole `docs/RELEASE-CHECKLIST.md`, sections 1 … 8 including 7 … 7p), then 1.0.0 (M6-15) on request.
- M16 (2026-11-19, on `develop`): done. Theme system (ADR-058): registry with palettes as runtime data (`themes`, iced theme named by the id, `palette()` returns `Arc`), ten built-in themes with their syntax pairings and sources in the notices, `derive` from ten main colors, feature color list of 1–4, theme ids and System mapping in `settings.json` with fallback note, askpass follows the theme, Appearance list with swatches, test against hard-coded colors. Dark and Light pixel-identical (all `ui_check` snapshots compared). Checklist 7o.
- Fixes after M15 (planning update 7, findings #38–#40, branch `fix/diff-highlighting-and-tools`, on `develop`): syntax highlighting without a line limit, progressive in blocks, oniguruma engine (ADR-047 amendment); word diff in Hunk, Inline and Split; custom diff and merge tools with presets via `git -c` (ADR-055). Checklist 7j.
- Finding #41 (planning update 8, branch `fix/sidebar-section-headers`, merged after update 7): left panel section headers in the full text color and semibold (the system font's SemiBold; fonts without it fall back to Bold by weight matching, e.g. Arial), hover background `bg_hover`, a one-physical-pixel hairline (`icons::Hairline`, snapped like the icons, M9-05) with 8 px extra space above every section but the first. Snapshots `ui_check_section_headers` (Dark/Light, 100/125 %, collapsed). Checklist 7k.
- Findings #42–#45 (planning update 9, branch `fix/commit-details-layout`, on `develop`): commit details without panel scroll (framed, scrolling file list, message box at most a fifth, hash row with one button, Expand/Collapse toggle); the message is read and edited in a modal (ADR-051 amendment, read-only for pushed commits and stashes); the details panel can be pinned to the bottom with a status bar button and a palette action (staging with the lists side by side and a draggable splitter, ADR-056); minimum window and pane sizes derived from constants, snapshots at the minimum size. Checklist 7l.
- Findings #46–#48 (planning update 10, branch `fix/sidebar-staging-splitters`, on `develop`): a hairline above every section of the left panel with equal space above and below the header; the Unstaged and Staged lists in the framed area of the commit details' file list (heights measured again); dragging a pane divider no longer grabs the scrollbar of the neighbouring pane (root cause and fix in the commit message of Q3). Checklist 7m.
- Finding #49 (planning update 11, branch `fix/language-mode`, on `develop`): the language of a single file is chosen in the status bar or the palette ("Change language mode…") and applies to every view of that file; stored in `session.json` for the life of the repository's tab (ADR-057); checklist section 7n.
- M15 (2026-11-13, on `develop`): done. Polish before 1.0.0 (findings #28–#37): conflict view for UTF-16 and 8-bit text (encoding kept byte for byte), repository editor picker fixed with short labels, Git flow production fallback to `init.defaultBranch`, GITFLOW finish flag on hover, Gitflow layout marked experimental, narrow Graph column with an overflow slot instead of the fade, pencil icon for editing commit messages and the commit prompt per commit, calmer start buttons, diff header icons with Blame, diff minimap, change author of unpushed commits (planning update 6, ADR-051 amendment). Headless snapshots show the read-only `text_editor` message boxes empty (simulator artifact, also before M15); the real app was checked under Xvfb.
- M14 (2026-11-12, on `develop`): done. Commit details like GitKraken: "commit: <sha>" header (click copies), framed selectable message box, author block with committer line, co-authors and parent links, file list with summary, sort, Path/Tree and "View all files"; editing the message of unpushed commits by a click (ADR-051: chain rebuilt with `commit-tree`, branch moved with `update-ref`, one undo step); relative time markers in the graph.

- M13 (2026-11-12, on `develop`): done. Git flow graph layout: classifier in `git-graph::flow` (live prefixes, Git's merge messages, topology), lane groups production | hotfix | release | development | features with type colors, toggle in the column menu, palette and Preferences (per repository, `gitloom.flowLayout`), faded labels and tooltips for deleted branches, performance in `docs/PERFORMANCE.md`. Planning update 4: ref menus (M13-06) and file menus (M13-07) like GitKraken. Fixes on the way: toggle tooltips removed, Date/SHA columns with fixed width, last-lane clipping.

- M12 (2026-11-12, on `develop`): done. Deselect on click and Stage/Unstage-only hover; toasts with plain-language errors (ADR-049); remote website links; conflict navigation and headers; operation state like GitKraken (graph row, details header, Conflicted/Resolved Files, Mark all resolved, Commit and merge / Abort); submodules; undo for stash push/drop/rename, stage/unstage, mark resolved, pull, remotes, upstream, submodule update; STASHES folders; multi-selection and bulk delete; palette settings toggles and deep links; commit prompt button; WSL notice, polling watcher and trust prompt (ADR-053). Fixes on the way: panel toggles in the status bar with filled icons, Classic Dark removed (ADR-054), prompt button look, CI (macOS key names, test identities, ownership test). Planning update 4 (2026-11-12): M13-06 ref menus and M13-07 file menus like GitKraken.

- M11 (2026-11-11, on `develop`): done. Style tokens (the extra theme built here was removed again on 2026-11-12, ADR-054); graph columns with own widths for every column, double click to fit, gear menu and Preferences options, horizontal scrolling with the header; stash node and "WIP on <branch>" label; Preferences → Editor (font, size, tab size, line numbers, word wrap, syntax highlighting); syntax highlighting with syntect/two-face in diffs, blame, file history and the conflict view; tree order branches before folders and tag folders; accent start buttons; Preferences as a modal; panel toggles; README screenshot from a fixture (`scripts/screenshot.sh`); docs, performance and release checklist 7e. Also: tooling (`just`, `dist` profile, more release targets, ADR-052), CI Linux jobs on `ubuntu-24.04` with a tolerant apt step, planning update 3 (M11-16, M12-13, M12-14, ADR-053).

- M10 (2026-11-11, on `develop`): done. Start screen like GitKraken's New Tab; clone with progress and cancel; init with default branch, README and bundled `.gitignore` templates; Preferences → Signing (GPG/SSH) and the signature badge; commit template (Repository → Commit); "Copy commit message prompt…" and Preferences → Templates with the stash message template; prune on fetch, `.orig` files, long paths, toolbar labels; external editor per repository; docs and release checklist 7d. Planning update 1 (2026-11-11) added M10-10/M10-11, M11-11 … M11-15, M12-10 … M12-12, M14 and ADR-051.

- M9 (2026-11-11, on `develop`): done. Stash pop/apply that conflicts is a normal conflict with a banner, Undo back to the exact state before and Drop/Keep stash (M9-01, M9-02; also undo/redo of clean pops and applies); conflicted files can be discarded, undoably (M9-03); reset on the HEAD commit, resets record unmerged index entries (M9-04); icons snap to whole physical pixels (M9-05); left panel order and GITFLOW tree like GitKraken (M9-06); summary counter inside the field (M9-07); docs and release checklist section 7c (M9-08). Also: the fetch-cancel test counts zombie helpers as stopped (containers whose PID 1 does not reap). Windows checks of M9 are in section 7c.

- 2026-11-11 (ADR-042): no releases until 1.0.0. M7 and M8 ship with 1.0.0; `release/1.1.0` merged into `develop` (deleting the remote branch is a maintainer to-do: the session gets HTTP 403); `master` stays at `v1.0.0-rc.4`. M9 … M13 run on `develop` one after another; 1.0.0 (M6-15) only when the maintainer asks, after the full release-checklist run. New principles: undo everything local (ADR-043), no dead ends (ADR-044).

M6 status (details in the task notes of `docs/milestones/M6-release-readiness.md`):

- Done: M6-01 identity, M6-02 identity values, M6-03 GPL-3.0-or-later + cargo-deny + third-party notices + About dialog, M6-04 app icon and metadata, M6-05 crash reports, M6-06 opt-in update check, M6-07 accessibility pass, M6-08 packaging (cargo-packager, ADR-031), M6-09 release workflow (dry run green on all targets), M6-12 user guide (`docs/user/`).
- Done with the maintainer: M6-11 (content approved, history rewritten to the GitHub noreply address). Claude Code part done, waiting for the maintainer: M6-13 (run `docs/RELEASE-CHECKLIST.md` on the packaged rc).
- M6-14: `v1.0.0-rc.1` tagged on `master`; the release workflow creates the draft pre-release. Repository public since 2026-11-06. Open for the maintainer: publish the draft, apply at SignPath (M6-10). Further rcs for findings of M6-10/M6-13; M6-15 (1.0.0) only when the maintainer asks.
- M7 started on `develop` on the maintainer's request (ADR-039): 1.0 fixes and 1.0.0 come from `master`, never from `develop`. Done: M7-01 … M7-12 and M7-14 (left panel tree, Hunk/Inline/Split diffs, Git flow with finish across conflicts and undo); also a fix for context menus that were too narrow for long branch names. Open: M7-13 (releases dropped, ADR-042); the GitKraken verification items of the M7 file and section 7a of `docs/RELEASE-CHECKLIST.md`.
- rc.2 (2026-11-09, `v1.0.0-rc.2` on `master`): M6-16 no console window on Windows, M6-17 toolbar pickers open the palette lists, M6-18 remotes in sync with the Git configuration (root cause: config reload keyed on the mtime of `.git/config` only). Open for the maintainer: publish the draft, confirm M6-16 and M6-18 on rc.2, check that the update check of an rc.1 build sees rc.2 (M6-14).
- rc.3 (2026-11-10, `v1.0.0-rc.3` on `master`, ADR-039: made from `master` on `release/1.0.0`, merged back into `develop`): M6-19 context menu width (backport), M6-20 empty `[remote "…"]` sections are not remotes (root cause of `github-fc`), M6-21 "Open file location" and "Copy file path" with absolute native paths, M6-22 scrollbars reserve their room, M6-23 no gaps between graph rows at fractional scales. Open for the maintainer: publish the draft, run the new items of section 7 of the release checklist.
- rc.4 (2026-11-10, `v1.0.0-rc.4` on `master` 6646605, maintainer request "Ja, rc.4 vorbereiten"): toolbar buttons center icon and label (fix requested by the maintainer, also on `release/1.1.0` and `develop`). Tagged and published by the maintainer on 2026-11-11 (the Claude Code session cannot push tags); the release workflow built the pre-release.
- 1.1 line (ADR-040, 2026-11-10): `release/1.1.0` branched from `develop` at 8327da8 (M7 complete including M7-15 … M7-18 and the rc.3 merge-back); M7-13 (releases dropped, ADR-042). M8 (repository settings and tools) is planned on `develop`: `docs/milestones/M8-repository-settings.md`.
- M8 (2026-11-10, on `develop`): M8-01 … M8-09 done (Repository group in the Preferences, identities with a global default, identity per repository, SSH key per repository, external editor). M8-10 (releases dropped, ADR-042).
- Hotfix v0.6.1 (2026-11-06): the v0.6.0 Windows CI hung in `cancel_before_start_stops_immediately`; network cancel no longer joins pipe readers after the kill and never starts Git for a cancelled token.
- Tooling added in M6: `cargo-deny`, `cargo-about`, `cargo-packager` (see Environment notes), headless UI checks with `iced_test` (ADR-035).
- Branches: `master` with `v0.1.0` … `v0.6.1`, `v1.0.0-rc.1` … `v1.0.0-rc.4`; `develop` (default branch on GitHub).

Earlier milestones (M1–M5) are described in their milestone files; the summary of M5 is in `docs/PLANNING-HANDOVER.md`.

Verified:

- `./scripts/check.sh` green on Linux (incl. cargo-deny and the notices check), clippy for the Windows target; CI green on `develop`; `master` v0.6.1 green on Linux, Windows and macOS.
- Release workflow: dry run green on Linux (Ubuntu 22.04, AppImage started under Xvfb), macOS universal (signature, lipo, dmg, start) and Windows x64/x86 (msi, zip, start). Linux artifacts downloaded and started locally.
- M6 UI changes checked headless with `iced_test` snapshots (ADR-035): the Windows desktop was locked, and keyboard input never reached WSLg windows.

Not done / known limitations:

- M4 known limitations (rebase conflict loses remaining prepared messages, revert without changes, autostash conflict notice): ROADMAP ideas backlog (open question 9).
- Real credential prompts, keyboard walkthroughs and the Windows runs of M2–M5 are collected in `docs/RELEASE-CHECKLIST.md` (M6-13).
- Partial clones: commit file lists show renames as deletion plus addition when blobs are missing (UX-PARITY).
- Follow-up proposals from M1-15 (pack mappings, allocator retention) stay open (`docs/PERFORMANCE.md`).

## Maintainer to-dos

Tasks only the maintainer can do. Claude Code adds new items here and ticks them off when done.

- [x] Test `fix/ref-selection-click`, then approve the merge into develop (finding #59, checklist 7v).
- [ ] Check finding #60 on Windows (checklist 7w), including the decision that a subfolder no longer opens its repository directly (it shows "Repository found in …" with "Open …").
- [ ] Final check before 1.0.0 (ADR-042): After M20 (planning update 18), not before: run the whole `docs/RELEASE-CHECKLIST.md` on Windows (all sections 1 … 8, including 7 … 7w: 7a … 7n, 7o themes (M16), 7p theme editor (M17), 7q theme revision (M18: Dusk against Zed's Ayu Mirage, Studio Dark against VS Code's Dark+, old theme ids, "Manage themes…", tab switch closes diff/blame/file history), 7r history files and visible failures (M19: files of a commit open as read-only copies, failures show toasts; no GitKraken items), 7s editor start and stash diffs (findings #56, #57: VS Code as editor on Windows, external diff of stash parts; no GitKraken items), 7t tool list (M20: fresh settings show only VS Code, New/Duplicate/Delete/Restore, validation, repository override and palette, older settings files; no GitKraken items), 7u editing shared commits (finding #58: commits that another local branch or a tag contains are refused with their names, stash without its base; no GitKraken items), 7v selection in the left panel (finding #59: click, Ctrl+click, Shift+click, deselect, delete with a selection, all themes; no GitKraken items), 7w opening a folder that is not a repository (finding #60: init here in the same tab, "Repository found in …" with "Open …", focus of an open parent tab, missing folder, worktree `.git` file); release dry-run artifacts or a local build), answer the GitKraken verification items still open in the milestone files (M13: development column position; M14: editing pushed commits, committer line, time marker buckets, Path/Tree in the staging lists; M15: narrow graph, GITFLOW hover buttons, minimap in the Hunk view, diff header icons, change author; fix after M15: diff position with the panel at the bottom, pin per repository or global, splitter at the right, GitKraken's minimum window size; M18-06: does GitKraken close the diff when switching tabs?; finding #60: does GitKraken offer the enclosing repository or init for a folder that is not a repository?; also listed in section 8 of the checklist), then ask Claude Code for 1.0.0.
- [ ] Delete merged remote branches on GitHub: pushing a branch deletion is refused here (HTTP 403 from the session's proxy), so `fix/editor-launch-and-stash-diff` and `feature/M20-01-tool-entries`, `feature/M20-02-manage-tools`, `feature/M20-03-entry-points`, `feature/M20-04-docs-close` stay on origin; all are merged into `develop`. `git push origin --delete <branch>` for each.
- [ ] ADR-033 brand check of the theme names (M16-05, ADR-058): "Dark+", "Light+", "Monokai", "GitHub Dark", "GitHub Light", "Solarized Light" name the looks of VS Code's default themes, Monokai, GitHub's own themes and Solarized (palettes MIT, credited in the third-party notices); "Dark", "Light", "Warm Dark" and "Warm Light" are generic. Confirm or ask for other names.
- [ ] Install `just` in WSL (`cargo install --locked just`) and on Windows (`winget install Casey.Just`), then try `just`, `just portable` (WSL, needs `sudo apt install mingw-w64`) and `just build win-x64` (Windows); see CONTRIBUTING → Building (ADR-052).
- [x] M6-18: restart Gitloom and report whether the empty remote `github-fc` is still shown. (root cause: empty section, fixed in M6-20)
- [x] rc.3: tag `v1.0.0-rc.3` pushed by the maintainer (the draft pre-release stays unpublished; rc.4 supersedes it).
- [x] rc.4: tag `v1.0.0-rc.4` pushed and the pre-release published (2026-11-11).

- [x] GitHub → Settings → General → Default branch: set to `develop`.
- [x] Push `master` (tags `v0.1.0` and `v0.2.0` are already on origin): `git push -u origin master --tags`
- [x] Delete the accidental `main` branch on GitHub (only after the default branch is `develop`): `git push origin --delete main`
- [x] M2-01: give Claude Code read access to CI results (the repository is private): install `gh` in WSL and run `gh auth login`, or export a fine-grained token with "Actions: read" as `GH_TOKEN`. Until then, please report failing CI jobs (Windows, macOS, Linux, MSRV) with their log.
- [x] Check the CI run of `develop` 7d9b15e (Windows fix): all jobs should be green. Locally verified with the Windows test binaries (GNU target, built in WSL, run on Windows with Git for Windows): 275 passed. CI builds MSVC.
- [x] M2-02: on Windows, check that no console window flashes up when Gitloom runs `git` (first visible with staging, M2-06).
- [x] M2-09: commit once through the commit box with the keyboard (type a summary, Ctrl+Enter); keyboard input cannot be injected in my WSLg test setup.
- [x] M2-01: run the app natively on Windows (`cargo run -p gitloom -- <repo>`) and check the shortcuts (checklist sent 2026-10-23, based on `docs/UX-PARITY.md`); report findings. First run: only shortcuts allowed in text fields worked; second run: all but Shift+J/K; both fixed on `develop`, please re-check Shift+J/K.

- [x] M3-08: rename a branch with the keyboard (verified in the M3-14 walkthrough against GitHub): right click a local branch → Rename… → edit the name → Enter; for a branch with an upstream choose "Rename remote too" and check the remote. (Menu, input, delete, force delete and remote delete verified by mouse; keyboard input did not reach the window in my session.)
- [x] Check the CI runs of `master` v0.4.0 (d4f9f4a) and `develop` (2d31663): both green (checked with `gh run list`, 2026-10-25). From now on Claude Code checks CI itself after each push to `develop`.
- [x] GitHub Actions: CI of `develop` checked on 2026-11-04 (billing fixed), green on Linux, Windows, macOS and MSRV.
- [x] M6-11: repository content approved; history rewritten to the GitHub noreply address (2026-11-06).
- [x] M6-14: repository public and private vulnerability reporting enabled (2026-11-06, by Claude Code on request).
- [x] M6-14: check and publish the draft pre-release `v1.0.0-rc.1` (Releases page). (obsolete: rc.4 published)
- [ ] ADR-042: delete the remote branch `release/1.1.0` (already merged into `develop`; the Claude Code session gets HTTP 403 on branch deletion): `git push origin --delete release/1.1.0`. The same applies to merged feature branches the session could not delete (`feature/M7-*`, `feature/menu-width`, `feature/plan-m8`, `feature/tooling-just`, `feature/ci-ubuntu-runner` and later ones): list them with `git branch -r --merged origin/develop` and delete all but `develop`, `master` and `release/1.0.0`.
- [ ] M6-10: apply at SignPath Foundation once the repository is public; create the project and signing policy, connect GitHub, and set the repository variable `SIGNPATH_ORGANIZATION_ID` (the release workflow has the step prepared).
- [ ] ADR-033 (name kept): optional trademark/domain check for "Gitloom"; decide before the repository goes public (M6-11) whether it stays under `a-denisov-psb` or moves to an own organization (then update `git_core::identity` and the remote).
- [x] GitHub Actions: jobs are not started ("recent account payments have failed or your spending limit needs to be increased", run 40330435175 for `develop` e048618, 2026-10-26). Please check Billing & plans; afterwards re-run the job (`gh run rerun 40330435175`) and check the CI of `master` v0.5.0. Resolved: CI runs again since 2026-11-04.

## Environment notes

- Rust ≥ 1.88 via rustup (`rust-toolchain.toml` selects stable with rustfmt and clippy).
- Linux needs X11/Wayland dev libraries and `libxkbcommon`. Without a GPU: `ICED_BACKEND=tiny-skia cargo run -p gitloom`.
- `git` is required for tests (temp repos are built with the CLI), not for running the app in M1.
- First full debug build takes a few minutes (iced + wgpu).
- License tooling (M6-03): `cargo install --locked cargo-deny` and `cargo install --locked cargo-about --features cli`; `check.sh` runs both when installed. After dependency changes run `./scripts/third-party-licenses.sh`.
- App icon (ADR-036): edit `crates/app/assets/app-icon/icon.svg`, then `./scripts/app-icon.sh`.
- CI Linux jobs run on `ubuntu-24.04` instead of `ubuntu-latest` (26.04), and their apt step may fail (`continue-on-error`, 4 min): on 2026-11-11 apt could not resolve the Ubuntu mirrors for hours on both images. The build needs none of the packages (X11/Wayland/xkbcommon are loaded at run time). Switch back to `ubuntu-latest` once apt works reliably again.
- Disk: the session's writable space is limited (about 40 GB); `target/` grows past it with incremental caches, cross builds and `dist` builds. Build with `CARGO_INCREMENTAL=0` and run `cargo clean` when space runs low.
- Packages (ADR-031): `cargo install --locked cargo-packager`, then `./scripts/package.sh` (Linux/macOS) or `scripts\package.ps1` (Windows) → `dist/`. Linux needs `file` (here a local copy from `apt-get download file libmagic1t64 libmagic-mgc`, since there is no sudo).
- Headless UI checks (ADR-035): `ICED_TEST_BACKEND=tiny-skia cargo test -p gitloom ui_check -- --ignored` writes PNGs to `target/ui-snapshots/`.
- Windows check from WSL: `cargo clippy --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings`; `cargo test --workspace --no-run --target x86_64-pc-windows-gnu` builds `.exe` test binaries (needs `mingw-w64`) that run on Windows through WSL interop when Git for Windows is installed. Copy them to a Windows folder first.

## Repository setup (once, by the maintainer)

```sh
cd gitloom
git init -b master
git add .
git commit -m "chore: layout shell (M0)"
git tag v0.1.0
git switch -c develop
```

Later, when moving to GitHub: create an empty repo, `git remote add origin <url>`, push `master`, `develop` and tags. Then remove the `git push` deny rule from `.claude/settings.json` if Claude Code should push feature branches and open PRs.

## First Claude Code session

1. Read `CLAUDE.md` and this file.
2. Run `./scripts/check.sh`.
3. `/next-task` starts the current milestone.

## Open questions

| # | Question | Raised | Status |
|---|---|---|---|
| 1 | Final project name ("Gitloom" is a working title) | M0 | decided (maintainer, 2026-11-05): keep "Gitloom" despite the collision with the GitLoom product (ADR-033); repository `github.com/a-denisov-psb/gitloom`; trademark/domain not checked |
| 2 | License confirmation (MIT OR Apache-2.0 provisional) | M0 | decided (maintainer, 2026-11-03): GPL-3.0-or-later (ADR-008), switch in M6-03 |
| 3 | Own ideas beyond GitKraken for the ideas backlog | M0 | open |
| 4 | Navigation direction of J/K (GitKraken docs table looks swapped) | M1 plan | done: confirmed by maintainer (J down/older, K up/newer) |
| 5 | Release flow: create `master` (and tag `v0.1.0` on the initial commit?) before M1-16 | M1 | done: `master` on the M0 commit, annotated `v0.1.0` |
| 6 | Memory target: accept "private memory < 300 MB" or require total RSS | M1-15 | done: private memory counts (ADR-012) |
| 8 | "Discard all": should it also reset staged changes like GitKraken might (reset --hard + clean)? M2-08 discards only unstaged changes and untracked files | M2-08 | decided (maintainer, 2026-10-23): if changes are staged, ask whether to discard them too; implemented |
| 9 | M4 known limitations, candidates for the backlog: (a) an interactive rebase that stops for a conflict loses the remaining prepared reword/squash messages (Git then stops at those steps; Continue uses the prefilled original message); (b) reverting a commit without changes fails in Git itself ("nothing to commit"), Gitloom shows Git's error; (c) an autostash that conflicts after a merge/rebase stays in the stash list without a dedicated notice (the conflicted files and the stash entry are visible) | M4-13 | decided (maintainer, 2026-10-26): all three go to the ROADMAP ideas backlog, no follow-up in M5 |
| 7 | Start screen path input as fallback for missing folder dialogs (Linux without XDG portal) — keep? | M1-08 | done: native dialog is the default on all platforms, path input stays as fallback |
