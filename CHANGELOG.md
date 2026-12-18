# Changelog

All notable changes to this project are documented here. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versioning: [SemVer](https://semver.org).

## [Unreleased]

### Added

- Gitflow layout: "Avoid crossing lines" (on by default, per repository, only available while the Gitflow layout is on; gear menu, Preferences → Repository → Gitflow and the command palette) places lanes that stay open longer further out, so the fork and merge lines of short branches no longer cross them.
- The commit of the checked-out branch (also a merge or a detached HEAD) has a halo ring in its lane color, as wide as the branch lines, so it is easy to find in the graph.
- Preferences → Appearance → **Names in context menus**: branch, remote branch and tag names inside menu entries can be Plain, Colored (bold, in the lane color of the branch; the default) or Pills (framed, like in the graph).
- **Folder** in the toolbar (between Editor and the gear) opens the repository in your file manager, like Alt+O.
- A Git lock file left behind by a crashed program no longer has to be deleted by hand: the "… failed" dialog shows the lock file's path and age and offers **Delete lock & retry**, which deletes the file and runs the same operation again. The button is disabled, with the reason as tooltip, while any Git process is running (named with its PID) or Gitloom is still busy in that repository; only `*.lock` files inside the repository's `.git` folder are ever deleted. If the file cannot be deleted (for example because another program holds it open), a message says why and the dialog stays open.
- Opening a folder that is not a Git repository is no longer a dead end: next to "Retry" the message offers **Initialize repository here…** (the init dialog set to exactly that folder; its files are kept, the new repository opens in the same tab), and when the folder lies inside a repository, "Repository found in …" with **Open <name>** (focuses the tab if that repository is already open). A subfolder of a repository now shows this message instead of opening the repository silently; a linked worktree or submodule (`.git` file) opens at its root as before.
- Nothing fails silently: when the editor, the terminal, the file manager or a link cannot be started, a message says so and why, with "Open Preferences" where a setting can fix it; actions that cannot run right now (an operation in progress, Git missing, nothing staged, …) explain themselves in a warning instead of a line in the status bar, and failures show the raw error under "Details". "No external editor set" appears for Alt+E, the toolbar button and the command palette. The same message shown twice replaces the first. Every disabled entry of the context menus names its reason.
- Files of a commit open in the external editor as they are in that commit, also on branches that are not checked out and for files that no longer exist ("Open in external editor" in the commit's file list and in the file history). Gitloom writes a read-only copy to `<temp>/gitloom-view/<commit>/…` and says so in a notice; copies older than a day are deleted at start-up. An unchanged file of the checked-out commit opens the real file; a deleted file opens as it was before the deletion; a file history entry opens under its name of that time. "Open file location" for a file that is not in the working tree opens its nearest folder and says so.
- Files of a stash open in the external editor too: untracked, staged and unstaged files each open the version you see in the diff as a read-only copy, and the messages say "stash" with the hash shown in the details.
- Your own themes: Preferences → Appearance → Manage themes… copies any theme ("New theme") and edits all its colors (main colors, more colors, lanes, Git flow colors with one to four feature colors, the syntax theme) with hex fields and sliders, a "Derive" button for the secondary colors, and a preview drawn in the edited colors only, with contrast warnings. Save, Save and use, Revert; Rename, Delete, Import (Replace or Keep both), Export and Open folder. Themes are JSON files in the `themes` folder next to the settings; broken files are listed with the reason. See the user guide page "Themes".
- Ten color themes: Dusk (the new default dark theme), Studio Dark, Monokai, Midnight, Warm Dark, Light, Studio Light, Sepia, Daylight and Warm Light, each with its own graph, Git flow and syntax colors. Preferences → Appearance shows them grouped into dark and light themes with a color strip; "Set: Theme ›" in the command palette lists them too. System now uses a dark and a light theme of your choice (Dusk and Light by default). Settings from earlier versions keep working (Dark opens as Dusk); a theme that cannot be found falls back to Dusk with a note. The password prompt follows the chosen theme.
- Syntax themes of their own for Dusk and Studio Dark, in the diff, blame, file history and conflict view; both can be chosen for your own themes too.
- Choose the language of a file like in VS Code: the status bar shows the language of the file in the center pane (diff, blame, file history, conflict view); a click opens a list (also the command palette action "Change language mode…") where you type to filter and pick a language, for example INI for `project.godot`. "Auto Detect" undoes it. The choice applies to that file in this repository until its tab is closed.
- Pin the details panel to the bottom like GitKraken: a button in the status bar (left of the details panel toggle) and the palette action "Move details panel to the bottom/right" move commit details and staging under the graph; the choice is remembered. At the bottom the staging area shows Unstaged and Staged files side by side with the commit message and the Commit button across the full width, and a grey bar between the lists and the message can be dragged. The panel toggle icon follows the position.
- Commit message modal: the button in the header of the commit details opens the full message in a window for comfortable reading; for commits that can be edited (not pushed yet) it also edits the message, the author and the commit prompt there ("Discard changes?" before closing with changes). Pushed commits and stashes open read-only with the reason and "Copy message". Palette action "Edit commit message…".
- Minimum window size (about 1000×670 at 100 % zoom, scaled with the zoom) and minimum widths for the left panel, the graph and the details panel; at the bottom the graph and the panel keep a minimum height.

- Changed characters within changed lines are highlighted like GitKraken (word diff): in a block of removed and added lines, each removed line is compared with the added line at the same position and only the differing parts get a stronger red or green background (e.g. only `pub(crate) ` when `fn x` became `pub(crate) fn x`). Hunk, Inline and Split, with syntax colors and word wrap; lines that have too little in common get no extra highlight.
- Your own list of external tools: Preferences → External tools → Manage tools… holds the tools you use, each with a name and commands for opening (`{path}`), diffing (`{local}`, `{remote}`) and merging (`{merged}`, optionally `{local}`, `{remote}`, `{base}`). Pick one tool each as external editor, diff tool and merge tool; diff and merge can also use Git's own configuration or any tool Git knows. A new installation lists only VS Code, which you can edit, delete and bring back with "Restore VS Code". New tool, Duplicate and Delete (it asks first and says where the tool is used); problems such as a diff command without `{remote}` show under the field. Diff and merge commands are kept in Gitloom's settings only and run through `git difftool` / `git mergetool` without writing to the Git config. Without a tool, Ctrl+D says "No external diff tool is defined." with "Define tool…", which opens External tools. Editor and tool choices from earlier versions are not taken over: choose them again in the new list; all other settings stay.

- Change the author of unpushed commits: "Change author…" in the commit menu (also for several selected commits; disabled with the reason of the first blocked commit) opens a dialog with the repository's identity, the saved identities and "Other…"; the message editor of the commit details looks like the commit panel and has an "Authored by …" row whose menu changes the author ("Keep original author" first). Author dates are kept; one undo step ("Change author", or "Edit commit" with a new message too).
- Diff minimap in the Inline and Split views like GitKraken: a strip right of the scrollbar marks every removed (red) and added (green) line (Split: removed left, added right) and shows the visible range; click or drag to jump there, the mouse wheel scrolls.
- GITFLOW section: feature, release and hotfix rows show a flag on hover that opens the finish dialog; while finishing is blocked (e.g. during a merge) the flag is muted and its tooltip says why (also in the branch menu).
- Time markers in the graph like GitKraken: a small pill at the right of the commit message where the relative date changes ("just now", "25 minutes ago", "yesterday", "3 days ago", "1 week ago", "2 months ago", "1 year ago"); updated every minute.

- Edit the message of a commit that was not pushed yet by clicking it in the commit details (also further back on the checked-out branch, across merges, as long as no other local branch or tag contains it): Save with Ctrl+Enter, Cancel with Esc, one Undo step. The working tree and index stay untouched. Pushed commits, commits that another branch or a tag also contains (the message names them), commits of other branches and running operations say why they cannot be edited. The same rules apply to "Change author…".

- Gitflow layout (graph column menu, command palette "Toggle Gitflow layout", Preferences → Repository → Gitflow): with Git flow initialized, the graph groups its lanes like the classic Git flow diagram, production left, then hotfix, release, development and features, one color per branch type, also for branches that were deleted long ago. Stored per repository.

- Clone a repository from the start screen: URL, where to clone to, folder name (derived from the URL), full path preview and "Clone submodules"; progress and Cancel in the dialog, credentials asked like for fetch; the clone opens in the tab. A failed or cancelled clone leaves no new folder behind.
- Start a local repository from the start screen: name, folder, default branch, README.md and a `.gitignore` template (C++, Go, Java, JetBrains, macOS, Node, Python, Rust, VisualStudio, Windows from github/gitignore); the files are committed as "Initial commit" when a Git identity is set.
- Preferences → General → Default branch name (`init.defaultBranch` in the global Git config).
- Preferences → Signing: GPG or SSH format, signing key (GPG secret keys listed, SSH keys from `~/.ssh` or a file), GPG program, "Sign commits/tags by default" in the global Git config; values set in the repository are shown as overrides. A commit that fails to sign says "Signing failed" and points to these settings.
- Preferences → Repository → Commit edits the commit template (Git's `commit.template`; without one, `.git/gitloom/commit-template.txt` is created) with "Apply this template to commit messages" and "Remove comments from commit messages"; an empty commit message is prefilled with its summary and description.
- "Copy commit message prompt…" (Staged Files header and staged file menu, command palette) builds a prompt for a tool of your choice: instruction, commit template, branch, recent commits, staged files with +/- counts and the staged diff within a size limit; preview, size and a reminder to check for secrets before copying. The instruction is edited in Preferences → Templates. No AI inside Gitloom.
- Preferences → Repository → External editor: a repository can use another tool of your list instead of the global editor (its command is stored in the repository's Git config); Alt+E, the toolbar button, the palette and the file menus follow it.
- Stash message template (Preferences → Templates, off by default): presets such as `{branch} · {datetime}` or a custom text with `{branch}`, `{date}`, `{time}`, `{datetime}`, `{sha}`, `{summary}`, with a preview; the toolbar and palette Stash use it instead of Git's default message.
- Small options like GitKraken: Preferences → General "Prune remote branches on fetch" (on; fetch, auto-fetch and pull use `--prune`) and "Support long paths" (Windows, `core.longpaths`); External tools "Delete .orig files after merging"; Appearance "Show toolbar labels".
- Commit details show the signature status after the author line ("Signed by …", unverified trust, key expired or revoked, key not available, "Bad signature").
- The left panel groups local and remote branches into folders at `/` like GitKraken: folders and remotes collapse with a click (remembered per repository), branch rows show a branch icon and the last name segment (full name in the tooltip), the checked-out branch is highlighted.
- Diff header: Hunk / Inline / Split toggle, also in the command palette; the choice is remembered.
- Inline diff view: the whole file with each change block marked by a bar with "Stage block" / "Unstage block" / "Discard block"; line selection works as in the Hunk view; "Previous change" / "Next change" arrows in the header, and opening a file shows its first change.
- Split diff view: old and new side by side with paired changed lines, the same block bars, line selection (removed lines on the left, added on the right) and change arrows; added and deleted files show the empty side as "File added" / "File deleted".
- Git flow (git-flow compatible): Preferences → Gitflow initializes, edits or removes it for the active repository; a GITFLOW section in the left panel lists features, releases and hotfixes; start them with the green "+", the menu of the development or production branch, or the command palette; finish them from their branch menu or the palette (merge commits, tag for releases and hotfixes, optional rebase and branch deletion). A finish that hits a conflict continues by itself after the conflict is resolved, also after a restart ("Continue finishing"). A finish is one Undo/Redo step.
- Diff views scroll horizontally (Shift+wheel, horizontal wheel, touchpad, scrollbar below the text) in Hunk, Inline and Split; line numbers and markers stay in place.
- While branches are hidden or soloed, "Viewing x/y · Show All" above the filter tells how many are shown and shows all again; LOCAL and REMOTE count "shown/total".
- Preferences → Identities: saved commit identities (name and email) with a default that can keep the global Git config up to date; on first use the global identity is imported. "Manage identities" in the command palette.
- Commit panel: "Committing as <name> <email>" shows the identity the next commit uses; a click (or "Choose identity…" in the palette, or Preferences → Repository → Identity) uses a saved identity in the repository, returns to the global one or saves the current one. Without an identity, Commit, Amend and Continue are disabled with "Choose an identity first".
- Preferences → Repository → SSH key: use a key from `~/.ssh` (or any key file) for fetch, pull and push of a repository (`core.sshCommand` in its Git config), or the system default; a custom SSH command is only replaced after confirmation. Authentication errors name the key.
- Preferences → External tools → External editor: a tool of your list with an open command (`{path}`). "Open repository in editor" (Alt+E, command palette, toolbar button "Editor" while an editor is set) and "Open in external editor" in the file context menus.

- Graph columns can be resized: drag the border at the right of any column header, Commit message included; only that column changes. A double click sets the width that fits the visible rows (Graph: all lanes, at most half the view; Commit message: back to filling the free space). A table wider than the window scrolls sideways (scrollbar below, Shift+wheel, horizontal wheel) with the header moving along; a narrower one lets the commit message fill. A Graph column narrower than its lanes fades out at the right edge. Widths are kept across restarts.
- Syntax highlighting in diffs (Hunk, Inline, Split), blame, file history and the conflict view, with colors per theme; multi-line comments and strings are right on every line. Shown plain first and colored a moment later; files over 1 MB or 20,000 lines stay plain with a note. Preferences → Editor → Syntax highlighting turns it off.
- Word wrap for diffs (Preferences → Editor): long lines continue on the next rows in the Hunk, Inline and Split views; line numbers and markers stay on the first row, selecting and staging lines works as before.
- Preferences → Editor like GitKraken: font (the monospace fonts installed), font size, tab size and line numbers for diffs, blame, file history and the conflict view.
- Stashes look like GitKraken's: a dashed square with a stash icon in the graph, labelled "WIP on <branch>" for Git's default message (or the message you gave, without the "On <branch>:" prefix) in the graph, STASHES and the details. Stashing without a message no longer passes an empty message to Git.
- Gear at the right end of the graph header: show or hide Author, Date and SHA, and "Reset column widths"; the same options are in Preferences → Appearance ("Show commit author / date and time / SHA in graph").
- "Open on GitHub" / "Open on GitLab" / "Open on Bitbucket" / "Open in browser" in the remote menu and "Open remote in browser" in the command palette open the repository's web page (derived from the remote URL, also for SSH remotes).
- Release packages for Windows on ARM64 (portable zip) and Linux ARM64 (AppImage, tar.gz), best effort, and a `.deb` package for Linux x64.

- A stash pop or apply that stops in conflicts is no longer an error: a banner says the stash was kept, offers Undo and, once the conflicts are resolved, "Drop stash" / "Keep stash"; the conflict view names the sides "Updated upstream" and "Stashed changes".
- Stash pop and apply can be undone (Ctrl+Z, toolbar, banner) and redone, with and without conflicts: files, index and stash list return exactly to the state before.
- Conflicted files without a running operation show a banner that explains how to get out, with "Discard conflicted files…".
- Conflicted files can be discarded (context menu, "Discard all", the banner) after a confirmation; undo brings back both sides and the conflict.
- "Reset <branch> to this commit…" is also offered on the HEAD commit: Mixed clears the index (also conflicts) and keeps the files, Hard discards uncommitted changes; Soft is disabled there. Undo restores conflicted files as well.
- Conflict view: "conflict n of N" above the output with ↑/↓ arrows and Alt+↑/↓ (also in the command palette) jumps between the open conflicts and wraps around at the ends.
- Submodules: the SUBMODULES section lists them (also nested ones) with their state (not initialized, out of date, modified, conflict); right click to update (with progress and Cancel), open in a new tab or the file manager, or copy the path; double click opens one in a tab; the header menu updates all. After a checkout, pull, merge or rebase a notification offers "Update" when submodules are out of date.
- Undo and redo for pull (the local part: fast-forward, merge or rebase), adding, removing, renaming a remote and editing its URL, setting and unsetting the upstream, and updating submodules.
- Undo and redo for Stash, Delete stash, stage and unstage (files, lines, hunks, blocks, all) and marking conflicts resolved.
- STASHES shows folders: a `/` in a stash's name puts it into a folder (default "WIP on <branch>" names are never split); stashes keep their order, folders follow, collapsed folders are remembered; the tooltip shows the full message and date. "Rename stash…" in the stash menu renames it in place (undoable).
- Select several branches and tags in the left panel with Ctrl+click and Shift+click and delete them in one step (local part undoable in one step, remote branches with one push per remote) or hide/show them in the graph.
- Command palette: Ctrl+Shift+P opens it too; every on/off setting can be toggled from it, Theme, Diff view, Stash message template and External editor have value lists, and "Preferences: …" entries open the Preferences at a page or setting (highlighted for a moment).
- A small sparkle button at the right end of "Committing as …" opens "Copy commit message prompt…" (disabled until changes are staged).
- Repositories Git refuses because their folder belongs to another user ("dubious ownership") show a plain explanation with "Trust this repository…" (adds them to `safe.directory` after a confirmation, then opens them); failed actions offer the same in their notification.
- Windows: repositories inside WSL (`\\wsl$\…`, `\\wsl.localhost\…`) show a notice why they are slow (with "Don't show again"), a "WSL: <distro>" badge in the recent list, and are watched by polling every 2 seconds.

### Changed

- Branch, remote branch and tag menus start with **Checkout** and **Create branch here**; merge, rebase and fast-forward follow, and Reset sits with Rename and Delete. The checked-out branch and tags (no Checkout) start with Create branch here.
- Branches and tags hidden behind "+N" in the graph are usable again: hovering the cell lists all refs of the row as pills that can be double-clicked (checkout), right-clicked (their own menu) and dragged; a click on "+N" keeps the list open until you click elsewhere or press Esc. The "+N" tooltip with the names is replaced by this list.
- Context menus are easier to scan: the main actions (checkout, merge, rebase, fast-forward, cherry-pick, revert, reset, delete, stash pop and drop) and, in the file menus, stage, unstage, discard, open in editor, open in diff tool, blame, history and open file location have an icon on the left, and reset, delete, drop stash and discard are drawn in red. The graph's branch and tag labels now use the lane color of their branch. No entry was removed or moved.
- While a context menu is open, the key it shows next to an entry (for example S for Stage) runs that entry; before, such keys did nothing.
- Graph column widths are now kept per repository instead of globally: narrowing a column in one tab no longer affects other repositories. Previously set widths are reset once to the defaults.
- Switching tabs closes the diff, blame and file history of the tab you leave, so coming back shows the graph (a conflict view with unsaved picks or edits stays open).
- The Unstaged and Staged file lists sit in the same framed area as the file list of the commit details, with the panel at the right and at the bottom.
- Commit details: the panel no longer scrolls as a whole. The file list has its own framed, scrolling area, the message box is at most a fifth of the panel height, the hash is left-aligned and the edit button moved from the box into the header row (shown while the pointer is over the header or the message). In Tree mode "Expand all" / "Collapse all" is one toggle in the first row of the list that follows the state of the folders.
- The right panel is called the details panel in menus, tooltips and the palette ("Toggle details panel", Ctrl+K as before).

- The section headers of the left panel (GITFLOW, LOCAL, REMOTE, STASHES, TAGS, SUBMODULES) stand out from the folders and branches below them: full text color, semibold, a hairline above every section (also the first) with the same space above and below the header, so collapsed sections look centered between their lines, and a light background on hover.
- Syntax highlighting works for files of any length (up to 8 MB; it stopped at 20,000 lines): colors appear block by block from the top while the rest stays plain for a moment; lines over 5,000 bytes stay plain. Highlighting is about three times faster (oniguruma regex engine).

- Diff header as icons like GitKraken: Blame (new: the file's blame at the commit of a commit diff, otherwise of the working file; disabled with the reason for untracked, stash, added and deleted files), History, change arrows, Hunk / Inline / Split as an icon toggle, External, Close; tooltips name the action and its shortcut.
- Start screen buttons are calmer: a light accent fill like the initials tile of the commit details (stronger on hover and press), title, shortcut and icon in the normal text color, about a quarter lower.
- Commit details: the message is always selectable text; a pencil at the top right of the message box (shown on hover) opens the editor of unpushed commits, muted with the reason as its tooltip when the message cannot be edited. A click on the text no longer opens the editor. The editor has a sparkle button that opens "Copy commit message prompt…" for that commit (its diff against the first parent, the commits before it).
- A Graph column narrower than its lanes no longer fades out: the nodes of every lane that does not fit are drawn in the column's last lane in their own colors and node styles (without lines), so every commit stays visible; at the minimum width all nodes sit on one line like GitKraken's collapsed graph. The minimum width now holds one whole lane.
- The Gitflow layout is marked experimental: "Experimental" pill and note in Preferences → Repository → Gitflow, "Gitflow layout (experimental)" in the graph column menu, "Toggle Gitflow layout (experimental)" in the command palette.
- Gitflow initialization proposes the Default branch name (`init.defaultBranch`) as production branch when the repository has neither `main` nor `master` (else `main`); the notes of both settings explain the difference.
- Commit details like GitKraken: "commit: <sha>" centered at the top (a click copies the full sha) and the message in a framed, scrollable box whose text can be selected and copied. The author block shows a larger avatar, "authored <date>", "committed by <name> <date>" when someone else committed, co-authors from `Co-authored-by:` trailers as small avatars, and the parents as links that jump to the parent. The file list shows a summary per kind ("1 added · 2 modified"), sorts A→Z or Z→A, switches between Path and Tree (Expand all / Collapse all) and can show all files of the commit (unchanged ones muted; a click shows the file's content); these options are remembered.

- File menus are ordered like GitKraken's and add File blame, Open in external diff tool (also for files of a commit), Open file location for commit files and Discard changes for staged files.

- Branch, remote branch and tag menus are ordered like GitKraken's and name the branch or tag; they also offer Create branch here, Reset to this commit and Copy commit sha.

- The Date and SHA columns of the graph always fit their content and can no longer be resized.

- The panel toggles in the status bar have no tooltip anymore; it covered the button.

- The commit message prompt button looks like the branch icons in the left panel (same size and muted color, also while disabled).

- The panel toggles moved from the toolbar to the status bar (left panel at the left end, commit panel at the right end); a filled icon shows that the panel is visible, without a highlighted background.

- A running merge, rebase, cherry-pick, revert or stash conflict shows like GitKraken instead of the bar at the top of the tab: a row in the warning color at the top of the graph ("A file conflict was found when attempting to merge into main"), a bar above the details of another commit ("1 file conflict in working directory · View conflict"), the panel title "Merge conflicts detected – Merging topic into main", Conflicted Files and Resolved Files, "Mark all resolved" (asks first when a file still contains conflict markers) and the buttons "Commit and merge" / "Continue rebase" … with "Abort merge" / "Abort rebase" … (Skip for rebase and cherry-pick).

- Conflict view side headers name the commit and branch like GitKraken ("A · Commit 1a2b3c4 on main", "B · Commit 5e6f7a8 on topic"), also during a rebase and a cherry-pick; stash conflicts keep "Updated upstream" / "Stashed changes".

- Errors that only inform appear as notifications at the bottom left instead of dialogs: a plain-language explanation of what went wrong and what to do, with Git's output under **Details** and **Copy**; they stay until closed. Up to three are shown; information closes after 6 seconds (not while the pointer rests on it). Dialogs that ask for a decision stay.
- A second click on the selected file in the right panel deselects it and closes its diff or conflict view (like Esc). Hovering a file shows only "Stage File" / "Unstage File"; Discard is in the file's context menu.
- New README screenshot, rendered from a scripted example repository (`scripts/screenshot.sh`).
- Two buttons at the right end of the toolbar show and hide the left panel and the commit panel (also Ctrl+J and Ctrl+K).
- Preferences open as a centered window over the app (the whole window when it is small); "×" or Esc closes them, Tab stays inside.
- The start screen buttons "Open a repo", "Clone a repo" and "Start a local repo" have one size and the accent color, with text chosen for good contrast in every theme.
- The left panel lists branches before folders on every level (LOCAL, REMOTE, GITFLOW, TAGS); TAGS groups tags into folders at `/` like the branches; the checked-out branch shows a check next to its branch icon, and rows of one level stay aligned.
- Author, Date and SHA no longer hide by themselves in a narrow window; the table scrolls sideways instead, and the column headers line up exactly with the rows.
- Release binaries are built with full link-time optimization (Cargo profile `dist`): smaller and slightly faster.
- The start screen is laid out like GitKraken's New Tab: Open a repo, Clone a repo and Start a local repo on the left; recent repositories, Customize (Preferences, Manage identities) and Resources (user guide, report an issue, release notes) on the right.
- The character counter of the commit summary sits inside the field at the right edge like GitKraken; it turns to the warning color at 10 characters left and red below 0.
- Left panel sections in GitKraken's order: GITFLOW (when initialized), LOCAL, REMOTE, STASHES, TAGS, SUBMODULES. GITFLOW shows a tree like GitKraken: the development and production branches and folders "feature", "release", "hotfix", listed alphabetically.
- Graph lines are thinner and turn with rounded 90° corners like GitKraken's instead of curves; WIP and stash edges are dotted.
- Preferences: the settings of the active tab's repository sit in a group "Repository · <name>" below the global categories (Gitflow for now); on the start screen the group is disabled.

### Fixed

- The selection in the left panel is now visible and matches the jump in the graph: a click on a branch or tag jumps to it and shows it as selected, also when it is the only one; Ctrl+click adds a row (and jumps to it) or removes it, Shift+click selects a range and jumps to the clicked row. Selected rows have their own background, a stronger shade of the hover color; the checked-out branch keeps its check.
- A stash whose base commit is no longer in the history is drawn without a line running to the bottom of the list; a note says that the base is gone.
- Windows: VS Code (and VSCodium) as external editor started with "The system could not start the program": Gitloom picked the shell script `code` instead of `code.cmd`. Program names without an extension are now looked up with the extensions of `PATHEXT` only; a file Windows cannot run says so in plain words.
- Files of a stash open in the external diff tool from the diff header button, Ctrl+D and the file menu alike, with the same two versions the diff in Gitloom shows (staged: HEAD and index, unstaged: index and working tree, untracked: nothing and the file). Only an untracked file of the working tree has nothing to compare.

- Dragging the divider between the panes no longer grabs the scrollbar of the neighbouring pane: the scroll position of the branch tree, the graph and the diff stays where it was, and the scrollbars next to a divider still work.
- Opening a conflicted file in the merge tool without a merge tool showed the "No diff tool" dialog.

- Preferences → Repository → External editor: "Use global setting" works from every state; the entries name the editor ("Use global setting (Zed)") instead of the whole command, which is shown in full below the picker.
- Conflicts in UTF-16 files with a byte order mark (as written by PowerShell) and in 8-bit text files (e.g. Latin-1) open in the conflict view like UTF-8 files; the resolved file keeps its encoding, byte order mark and line endings. The encoding is shown next to the path; versions in different encodings and binary files explain why only a whole side can be taken.
- The node in the rightmost lane of the graph was cut off by 2 px and lost its initials.

- Commit and stash details say "1 changed file" instead of "1 changed files".
- Icons stay sharp at fractional zoom levels and display scale factors (110 %, 125 %, 150 %): their size and position snap to whole physical pixels.
- UTF-16 text files with a byte order mark (for example written by PowerShell 5) are shown as text with their encoding instead of "Binary file not shown"; their lines, blocks and hunks cannot be staged one by one, the whole file can.

## [1.0.0-rc.4] - 2026-11-10

Fourth release candidate of Gitloom 1.0: centered toolbar buttons.

### Fixed

- Toolbar buttons center their icon and label.

## [1.0.0-rc.3] - 2026-11-10

Third release candidate of Gitloom 1.0: fixes for context menus, remotes, file locations, scrollbars and the graph.

### Fixed

- Context menus are as wide as their longest entry (up to a maximum; longer entries end in "…" with the full text as tooltip), so long branch names no longer stick out of the menu.
- Empty `[remote "…"]` sections in the Git configuration no longer show up as remotes that cannot be removed.
- Windows: "Open file location" selects the file in Explorer, also in folders with spaces in their names.
- "Copy file path" copies the full path of the file.
- Scrollbars no longer cover counts and buttons in the left panel and other lists.
- No more thin gaps between the rows of the commit graph at display scales like 125 %.

## [1.0.0-rc.2] - 2026-11-09

Second release candidate of Gitloom 1.0: no console window on Windows, working repository and branch pickers, and remotes that stay in sync with the Git configuration.

### Fixed

- Windows: no console window opens next to Gitloom.
- The repository and branch pickers in the toolbar open the recent repositories and the branch list.
- The left panel no longer shows remotes that were removed or renamed outside Gitloom: changes to any Git config file (also several quick writes, rewrites by tools and the global config) are picked up without a restart.
- Remotes defined in the global Git configuration are marked in the left panel; Remove, Rename and Edit URL are disabled for them, since Git cannot change them from the repository.
- Removing, renaming or editing a remote that no longer exists reloads the repository and says so in the status bar instead of showing Git's error.

## [1.0.0-rc.1] - 2026-11-06

First release candidate of Gitloom 1.0: installers for Linux, macOS and Windows, a new license (GPL-3.0-or-later), crash reports, an opt-in update check, an accessibility pass and a user guide.

### Added

- Keyboard access: Shift+F10 or the Menu key opens the context menu of the selected commit (↑/↓ and Enter choose an entry); Tab / Shift+Tab move between input fields; Pull, Push, Stash and Pop stash are in the command palette.
- Update check, opt-in (Preferences → General, off by default): once a day Gitloom asks GitHub for the latest release and shows "Gitloom X is available" in the status bar with a link to the release notes. Nothing is downloaded or installed.
- Crash reports: if Gitloom crashes, a local report (version, OS, message, backtrace) is written to the data folder; the next start offers "Open report folder" and "Copy report" in the status bar. Nothing is uploaded.
- App icon for the window, taskbar/dock and packages; Windows executables carry version information; Linux desktop entry and AppStream metadata.
- User guide in `docs/user/` (getting started, coming from GitKraken, daily workflow, branches and remotes, merge/rebase/conflicts, undo, settings, privacy, troubleshooting, known limitations), linked from the README and the About dialog.
- About dialog (command palette "About Gitloom", or the button at the bottom of the Preferences): version, commit, license, links to the repository and the issue tracker, and all third-party components with their licenses.

### Changed

- Gitloom is now licensed under the GNU General Public License v3.0 or later (previously MIT OR Apache-2.0). Third-party licenses are listed in `THIRD-PARTY-LICENSES.md`.

### Fixed

- Esc closes a dialog, form or menu with one press also while one of its input fields has focus.
- Focused input fields show a clearly visible focus ring in both themes; icon-only buttons (zoom, disabled Stash/Pop in the compact toolbar) have tooltips.

## [0.6.1] - 2026-11-06

### Fixed

- Cancelling a network operation can no longer hang when a Git helper process outlives the cancel (seen on Windows); an operation cancelled before it started no longer starts Git.

## [0.6.0] - 2026-11-04

### Added

- Open the repository in a terminal (Alt+T or the toolbar's Terminal button) or in the file manager (Alt+O); the terminal command can be set in Preferences → External tools.
- External diff and merge tools: Ctrl+D or "External" opens the shown diff in your diff tool, "Open in merge tool" resolves a conflict in your merge tool (Git's configuration, or a tool chosen in Preferences → External tools).
- Avatars from Gravatar, opt-in (Preferences → Appearance, off by default): round author pictures in the graph, the commit details and the file history. Only a hash of the email address is sent; results are cached for seven days. When off, Gitloom makes no network requests besides Git's own.
- Blame: the file history has a Blame mode (working copy or any commit of the history) with author, commit and age per block of lines; clicking a block shows that commit.
- File history: right click a file → "File history", the "History" button of the diff, or Ctrl+Shift+H to pick a file. Shows every commit that changed the file (following renames) with its diff; "Show in graph" jumps to the commit.
- Hide and solo branches: the eye on hover in the left panel or the branch menu hides a branch from the graph, "Solo" shows only the soloed branches (and HEAD); a remote's menu hides or shows all its branches. Remembered per repository.
- Commit search (Ctrl+F or the magnifier above the graph): message, author, email or SHA; other commits are dimmed, Enter / Shift+Enter jump between matches.
- Command palette (Ctrl+P): run any action by typing part of its name; open a recent repository (Ctrl+Shift+O) or check out a branch from the palette.
- Keyboard shortcut list (Ctrl+/): all shortcuts grouped like GitKraken's, with a filter.
- Icons (Lucide) in the toolbar, sidebar, graph, file lists and banners instead of text symbols; a combined local/remote pill shows a cloud icon with the remote names as tooltip.
- Zoom (Ctrl+= / Ctrl+- / Ctrl+0, 70–200 %, remembered) and fullscreen (F11).
- Light theme: Preferences → Appearance → Dark, Light or System (follows the operating system).
- Preferences (Ctrl+, or the gear button): the auto-fetch interval can be changed (0 turns it off). Preferences are stored in `settings.json` next to the session; the interval set before is taken over.

### Fixed

- In a narrow window or at high zoom the toolbar shows icons only, so no button is cut off.
- A context menu that fits neither below nor above the cursor (small window, high zoom) no longer jumps to the top of the window.

## [0.5.0] - 2026-10-26

### Added

- Select several commits in the graph: Ctrl+click toggles, Shift+click selects a range, Shift+↑/↓ extend the selection. The right panel lists the selected commits.
- Merge and fast-forward from the branch context menu ("Merge X into Y", "Fast-forward Y to X", and for remote branches "Fast-forward L to origin/L" for a local branch that is behind). Local changes that block a merge can be stashed and re-applied automatically.
- A rebase over merge commits asks first, the interactive rebase panel names the merges it drops, and conflicts in files larger than 2 MB offer taking one side's file.
- Undo and redo for merge, fast-forward, rebase, interactive rebase, cherry-pick, revert, reset (a hard reset restores the discarded changes), reword and squash. An operation that stopped with conflicts gets its entry when it is completed; aborted operations leave none.
- Drag a branch (graph pill or sidebar) onto another branch: fast-forward, merge, rebase or interactive rebase from the menu that opens.
- Reset the current branch to a commit (soft, mixed or hard) from the commit menu; a hard reset is confirmed and lists the changes that will be lost.
- Cherry-pick one commit (commit menu) or several (multi-selection, applied oldest first) and revert a commit; merge commits ask for the parent. An empty result offers "Skip" or "Commit empty".
- "Edit commit message" in the commit menu (HEAD is amended, older commits are reworded by a rebase) and "Squash N commits" for a contiguous multi-selection, both with a message dialog.
- Interactive rebase: "Interactive rebase from here" in the commit menu opens a panel to pick, reword, squash, fix up, drop and reorder (drag or Alt+↑/↓) the commits; reword and squash messages are edited inline before starting.
- Rebase from the branch context menu ("Rebase Y onto X"); conflicts stop in the banner and the conflict view, local changes can be stashed and re-applied automatically.
- Conflict resolution view: click a conflicted file to pick hunks or single lines from "ours" and "theirs", edit the output, then "Save and mark resolved". Binary and delete/modify conflicts take one side's file. Line endings are kept.
- Continue, Skip and Abort for merges, rebases, cherry-picks and reverts in progress, from the banner or the commit panel ("Continue rebase"); the commit message can be edited before continuing. Conflicted files get their own section in the staging panel.

### Changed

- Shift+↑/↓ now extend the commit selection; jumping to the first parent or child on the branch stays on Shift+J/K.

### Fixed

- Right click on a commit in a scrolled graph opened its menu off screen (and a drop from a scrolled graph likewise); opening a menu or dialog no longer resets the graph's scroll position.

## [0.4.0] - 2026-10-25

### Added

- Detached HEAD: the commit panel reminds you to create a branch, and leaving a detached HEAD with commits that are on no branch or tag asks first, offering "Create branch".
- Undo and redo for checkout, creating, deleting and renaming branches, and creating and deleting tags (local). Nothing is undone if the branch or HEAD moved in the meantime; fetch, pull and push are not undoable.
- Complete context menus on commits (checkout, create branch/tag, copy SHA/message), local branches (checkout, pull, push, upstream, rename, delete, tag, copy name), remote branches, tags, remotes and stashes, in the graph, on ref pills and in the sidebar. Merge, rebase, cherry-pick, revert and reset are shown disabled until a later version. Pull and push also work for branches that are not checked out (pull fast-forwards only).
- Upstream and remotes: set or unset a branch's upstream from its context menu (also offered when Pull finds no upstream); add remotes with "+" in the REMOTE section; right click a remote to fetch it, edit its URL, rename or remove it. Remotes without fetched branches are listed too.
- Tags: "Create tag here" in the commit menu (annotated when a message is given); right click a tag to push it, delete it locally or on a remote, or copy its name. With several remotes Gitloom asks which one.
- Rename and delete branches from their context menu (sidebar and graph): rename inline, optionally renaming the upstream branch on the remote too; delete asks first and offers a force delete for unmerged branches; the checked-out branch cannot be deleted. Remote branches can be deleted on the remote.
- Create branches like in GitKraken: toolbar Branch or Ctrl+B opens a name input at the selected commit (the WIP row means HEAD), also "Create branch here" in the commit menu; invalid or taken names are flagged while typing, Enter creates and checks out the branch, Esc cancels.
- Checkout: double click a local branch (sidebar or graph) to switch to it, a remote branch to create and switch to its tracking branch, or right click a commit for "Checkout this commit" (detached HEAD, after a confirmation). If local changes are in the way, Gitloom offers "Stash and checkout".
- Push from the toolbar: the current branch goes to its upstream; a branch without upstream opens a dialog for remote and branch name and sets the upstream. A rejected push offers Pull or a force push (with lease, after a confirmation); a force push is refused if the remote changed since the last fetch.
- Pull from the toolbar: fast-forward if possible, fast-forward only or rebase, chosen in the Pull dropdown; the last choice becomes the button's mode (stored in the session file). Without an upstream branch a dialog explains why; a pull that stops in a conflict offers to abort the merge or rebase.
- Fetch all remotes from the Pull dropdown or with Ctrl+L, with progress and Cancel in the status bar. Open repositories fetch automatically every 5 minutes (`auto_fetch_minutes` in the session file, 0 = off); auto-fetch skips busy repositories and merges/rebases in progress, yields to your own operations and reports failures once in the status bar.
- Gitloom answers Git's and SSH's credential and host key prompts with a small window (masked for passwords and passphrases, Yes/No for host keys) when no credential helper or ssh-agent can; Gitloom never stores credentials. Authentication errors explain what to check.

### Fixed

- Changes to `.git/config` made outside Gitloom (new remotes, upstreams) refresh the open repository.
- Remotes added and upstream branches set outside Gitloom (or by a first push) now show up without reopening the repository.
- The banner of a merge started by `git pull` named the local branch twice ("Merging main into main"); it now names the remote branch.
- Context menu entries no longer wrap into the next entry when the label is long.
- Stash details showed "0 changed files" for stashes with only untracked files (or only staged changes): they now list staged, unstaged and untracked files in separate sections, and each file opens its diff.
- The author line in commit and stash details no longer shows a lone "·" when the email is empty.

## [0.3.0] - 2026-10-23

### Fixed

- Shift+J / Shift+K moved like J / K instead of jumping along the branch: iced reports letter keys without modifiers ("j" plus Shift).
- Keyboard shortcuts outside text fields (navigation, tabs, panels, staging, undo, F5, Ctrl+O, …) did nothing: the check whether a text field has focus gave no answer when one of the checked fields was not on screen, which was always the case.
- An open repository no longer causes constant background CPU load (about 0.5 %): file access events from Gitloom's own ignore checks kept re-triggering the change detection.
- Diffs of modified files in repositories with CRLF conversion (`core.autocrlf`, `eol` attributes) or clean filters now match `git diff` instead of showing every line as changed.

### Added

- Commit from the commit panel: summary with a 72-character counter, description, Ctrl+Enter (Ctrl+Shift+Enter stages everything first), Ctrl+Shift+M focuses the summary. Hooks run as usual; failures show the hook output and keep the message. The description is prefilled from `commit.template`, a merge in progress prefills its message and the commit concludes the merge.
- A merge, rebase, cherry-pick or revert in progress shows a banner in the tab ("Merging topic into main", "Rebasing topic onto main (step 2 of 5)"); actions that would break it are disabled with the reason in the tooltip. Committing concludes a merge, cherry-pick or revert with Git's prepared message.
- Partial (blobless) clones: file contents that were never downloaded are fetched through `git` when a diff needs them ("Fetching missing content…"); without `git` the diff explains that the content is not available locally.
- When another Git process holds a lock (`index.lock`), the failed operation offers "Retry"; Gitloom never deletes the lock.
- Undo and redo for commit, amend and discard (toolbar with the action named in the tooltip, Ctrl+Z, Ctrl+Y / Ctrl+Shift+Z). Undoing a commit keeps its changes staged; nothing is undone if the repository changed in the meantime.
- Stashes: toolbar Stash (includes untracked files) and Pop; stashes appear in the graph attached to their base commit; right click on a stash (sidebar or graph) offers Apply, Pop and Delete.
- "Amend previous commit" checkbox: fills the message from HEAD, allows message-only amends and warns when HEAD is already pushed.
- Discard changes of a file (hover button, context menu), a hunk, selected lines or all changes (with staged changes, the dialog asks whether to discard them too), always after a confirmation; the content before the discard is kept for undo. File context menu: Ignore (appends to `.gitignore`) and Open file location.
- Stage or unstage single hunks ("Stage hunk" in the hunk header) and selected lines (click, Shift+click, Ctrl+click, then "Stage selected lines") in the diff view; the diff reloads at the same position.
- Stage and unstage files: hover button on a file row, "Stage all changes" / "Unstage all changes", context menu, S / U for the shown file and Ctrl+Shift+S / Ctrl+Shift+U for all. After staging the shown file, the next unstaged file's diff opens.
- Changes made outside Gitloom (editor, build, `git` in a terminal) appear automatically within a second; build output in ignored folders causes no refresh. Window focus only reloads the working tree status while the file watcher runs.
- Right click on a changed file opens a context menu ("Copy file path"); failed Git operations show a dialog with the full Git output and a "Copy" button.
- Gitloom looks for `git` (2.34 or newer) at startup; without it the app stays read-only, shows a one-time notice and explains the reason on disabled write actions.

## [0.2.0] - 2026-10-21

### Added

- Real repositories are read with gitoxide in the background: history, branches, tags, stashes, working tree status and commit details. The UI stays responsive while loading.
- Refresh with F5 and automatically when the window regains focus; load errors are shown in the tab with a "Retry" button.
- Open repositories from the start screen (native folder dialog, Ctrl+O, or a typed path) or the command line (`gitloom <path>...`); a subfolder opens its repository, an already open repository switches to its tab.
- Tab shortcuts: Ctrl+T, Ctrl+W, Ctrl+Tab / Ctrl+Shift+Tab, Ctrl+1…9 (Cmd on macOS).
- Session restore: open tabs, active tab and pane sizes come back on the next start; the start screen lists up to 20 recent repositories. A missing repository can be removed from the recent list.
- Ctrl+J / Ctrl+K toggle the left panel and the commit detail panel.
- The commit list renders only visible rows, so repositories with 100 000 loaded commits scroll smoothly; selecting a branch in the sidebar scrolls its commit into view. Author, date and SHA columns hide automatically when the graph needs the space.
- Keyboard navigation in the graph: ↓/J and ↑/K, Shift+↓/Shift+J to the first parent, Shift+↑/Shift+K to the child on the same branch, Ctrl+Home/Ctrl+End (Cmd+↑/↓ on macOS) to the first/last commit, Ctrl+Alt+F focuses the sidebar filter, Esc closes the diff. Shortcuts pause while a text field has focus.
- Read-only diff view for commit, staged, unstaged and untracked files: hunk headers, old/new line numbers, colored added/removed lines, clear messages for binary and very large files. Esc or × returns to the graph at the same scroll position.
- Lane graph: stable lanes with curved merge and fork lines, colored per branch, commit nodes with author initials, small merge nodes and a hollow WIP node with a dashed line to HEAD. Local and remote branches on the same commit share one pill; further references collapse into "+N" with a tooltip.

- Project documentation: roadmap, M1 plan, architecture, decisions, UX parity reference, handover.
- Tooling: workspace lints, rustfmt and clippy config, check scripts, CI workflow, Claude Code setup.

### Changed

- No sample data anymore: actions that are not available yet (Undo, Redo, Pull, Push, Branch, Stash, Pop, Terminal, pickers, staging and committing) are disabled and explain "Not available yet".
- Detached HEAD shows as `HEAD (abc1234)` in the branch picker and as a HEAD pill in the graph; local branches show commits ahead/behind their upstream (↑/↓); a truncated history ends with "History truncated at 100 000 commits".

## [0.1.0] - 2026-10-20

### Added

- Layout shell modeled on GitKraken: repository tabs, toolbar, sidebar, commit graph table with WIP row, staging panel, commit details, diff placeholder, status bar, resizable panes.
- `git-core` crate with domain types, `GitBackend` trait and sample backend.
