# Release checklist (1.0)

Consolidated manual checks for the first release (M6-13). They replace the M2–M5 items formerly under "Maintainer to-dos" in `HANDOVER.md`. Run them against the **packaged build** of a release candidate (the `.msi`/`.zip`, `.dmg`, `.AppImage` from the release workflow), not `cargo run`. Use a throwaway clone and, for remote checks, a throwaway branch and tag on GitHub (e.g. `e2e-windows`).

Mark each item `[x]` (works), or `[!]` with a short note (problem). Claude Code fixes the findings and re-runs the affected tests.

Platforms: **W** = Windows (required), **M** = macOS (if a Mac is available; otherwise CI only), **L** = Linux (AppImage).

## 1. Install and start

- [ ] W: `.msi` installs (administrator prompt), Start menu entry with icon, app starts; uninstall works. Note the SmartScreen behavior of the unsigned (later: signed) installer.
- [ ] W: portable `.zip` unpacked to a user folder starts without installation.
- [ ] W: app icon in the window title, taskbar and Alt+Tab; Explorer → Properties → Details shows product name, version and copyright.
- [ ] W x86: the x86 `.msi`/`.zip` starts on 32-bit Windows or as 32-bit process (best effort).
- [ ] M: `.dmg` → drag to Applications; first start blocked by Gatekeeper, right click → Open works (as described in the README); icon in the Dock.
- [ ] L: AppImage starts on Ubuntu 22.04 (or newer); icon in the window list.
- [ ] All: Help → About (palette "About Gitloom" and Preferences → About): version and commit match the release; License, Third-party licenses (opens the shipped file), User guide, Repository and Report an issue open correctly.
- [ ] All: `SHA256SUMS` matches the downloaded files (`certutil -hashfile <file> SHA256` on Windows).

## 2. Keyboard (all views; Windows required)

- [ ] Ctrl+/ shortcut list opens, filters, Esc closes.
- [ ] Ctrl+P palette: ↑/↓ wrap, Enter runs, Esc closes; "Checkout branch…" then Backspace twice returns to the actions; Ctrl+Shift+O lists recent repositories. Pull, Push, Stash and Pop stash run from the palette.
- [ ] Ctrl+F search: typing dims non-matching rows and shows "n of m", Enter / Shift+Enter jump, Esc closes and keeps the selection.
- [ ] Ctrl+B creates a branch: type a name (an invalid one shows a red border with the reason), Enter creates and checks it out, Esc cancels.
- [ ] Graph: ↑/↓/J/K, Shift+J/K, Shift+↑/↓ extend the selection, Ctrl+Home/End; Shift+F10 (and the Menu key) opens the commit menu, ↑/↓ and Enter run an entry, Esc closes.
- [ ] Forms: "+" in the REMOTE section (type name, Tab to URL, Enter), rename a remote and a branch from their context menus (type the new name, Enter; with an upstream "Rename remote too"); Esc closes each form with one press.
- [ ] Staging area (details panel): type a summary, Tab to the description, Ctrl+Enter commits; Ctrl+Shift+M focuses the summary; Ctrl+Shift+Enter stages all and commits.
- [ ] Interactive rebase panel: P/R/S/F/D, ↑/↓, Alt+↑/↓, typing into a reword message.
- [ ] "Edit commit message" with a typed change (HEAD and an older commit) and "Squash N commits" after a Ctrl/Shift+click multi-selection.
- [ ] Ctrl+= / Ctrl+- / Ctrl+0 zoom, F11 fullscreen, Ctrl+, Preferences, Ctrl+J / Ctrl+K panels, Ctrl+T / Ctrl+W / Ctrl+Tab / Ctrl+1…9 tabs.
- [ ] Focus ring visible in Dark and Light on every input field.

## 3. Daily workflow on Windows (formerly M2)

- [ ] No console window flashes up when Gitloom runs `git`.
- [ ] No console window when starting Gitloom from the Start menu, the zip and a terminal; the terminal returns to the prompt right away (M6-16).
- [ ] HTTPS credential prompt and interactive rebase still work with the release build (M6-16).
- [ ] Line staging in a CRLF repository (`core.autocrlf=true`): stage and unstage single lines and hunks; `git diff --cached` matches.
- [ ] Commit, amend (message only and with changes), undo and redo of both.
- [ ] Stash with an untracked file, Pop; discard a file and a hunk, then undo.

## 4. Branches and remotes on Windows (formerly M3)

- [ ] Walkthrough against the GitHub remote: Fetch all, create branch (Ctrl+B), push with upstream, pull (fast-forward), rejected push → Force push (once without and once after a fetch), create/push/delete a tag, rename a branch including the remote, delete remote and local branch, checkout of a remote branch. Afterwards GitHub has no leftovers.
- [ ] Credentials: HTTPS with Git Credential Manager (no Gitloom prompt when GCM has the credential); with the credential removed, Gitloom's prompt window appears and Esc cancels it.
- [ ] L: SSH with a passphrase-protected key without ssh-agent: Gitloom's prompt asks for the passphrase; an unknown host key asks Yes/No.
- [ ] Remove, rename and add a remote in a terminal while Gitloom is open: the left panel follows (M6-18).

## 5. History editing on Windows (formerly M4)

- [ ] Merge with a conflict resolved in the conflict view; rebase with a conflict (Continue, Skip, Abort); interactive rebase with reorder, squash, reword and drop; cherry-pick of three commits via Ctrl/Shift+click; revert; reset soft/mixed/hard. Undo and redo each; compare the trees with the Git CLI.
- [ ] Git for Windows runs Gitloom as editor during rebase and reword (no hanging command, no terminal).

## 6. Productivity on Windows (formerly M5)

- [ ] Dark and Light at 100 % and 200 %: all views readable, no cut-off buttons.
- [ ] Alt+T opens Windows Terminal (else PowerShell/cmd) in the repository; Alt+O and "Open file location" open Explorer with the file selected.
- [ ] M: Alt+T opens Terminal.app, Alt+O Finder.
- [ ] Hide/solo in the sidebar, file history and blame, avatars on/off, an external diff tool (Ctrl+D) and merge tool ("Open in merge tool").

## 7. New in 1.0

- [ ] Update check: off by default (no request; check with a firewall log or Resource Monitor if in doubt). Turned on in an `rc.1` build after `rc.2` is published: the status bar shows "Gitloom 1.0.0-rc.2 is available", Release notes opens the release page, Dismiss hides it until the next version.
- [ ] Crash report: not triggerable in release builds; if a crash happens during the checks, the next start shows the notice, Copy report and Open report folder work.
- [ ] Privacy: with avatars and update check off, Gitloom opens no network connection besides Git's (auto-fetch).
- [ ] Context menus with long branch names (create a branch with a 60+ character name, drag it onto another branch, right click it in the left panel and in the graph) are as wide as their longest entry; entries cut with "…" show the full text as tooltip.
- [ ] The empty remote `github-fc` (empty `[remote "github-fc"]` section in `.git/config`) is no longer listed; afterwards remove the section with `git config --remove-section remote.github-fc`.
- [ ] In a repository whose path contains a space: "Open file location" on a file in a subfolder selects it in Explorer; "Copy file path" copies the full Windows path.
- [ ] Left panel with more branches than fit: the scrollbar does not cover the counts.
- [ ] Graph at 125 % Windows scaling and zoom 110 %/120 %: no gaps between rows in lines or row backgrounds.
- [ ] Toolbar: icon and label of every button (Undo … Pop, Terminal, Settings) are centered, also at 125 % scaling and in the compact toolbar of a narrow window.

## 7a. New in 1.1 (M7; Windows required, Linux checked in CI)

- [ ] Left panel: folders collapse and stay collapsed after a restart; "Viewing x/y · Show All" appears when hiding a branch; drag and drop, double click and the branch menu work on branches inside folders.
- [ ] Diff views: switch Hunk / Inline / Split on an unstaged, a staged and a commit diff; stage, unstage and discard a block and selected lines in Inline and Split (also a CRLF file); the arrows jump between changes; the mode survives a restart.
- [ ] A 2 MB text file scrolls smoothly in Inline and Split.
- [ ] Git flow: initialize in Preferences on a repository without `develop`; start a feature from the green "+", finish it with "Delete branch"; start and finish a release (tag created, merged into main and develop); Ctrl+Z undoes the finish, Ctrl+Y redoes it.
- [ ] Release finish with a conflict in the merge into develop: resolve in the conflict view, Continue, the finish completes by itself; close Gitloom while the conflict is open, reopen, "Continue finishing" completes it.
- [ ] A repository initialized with the `git-flow` CLI (Git for Windows ships it) shows the GITFLOW section; one initialized by Gitloom works with `git flow feature start` in a terminal.
- [ ] Diff with a line longer than the view: Shift+wheel and the horizontal scrollbar scroll it in Hunk, Inline and Split; line selection still works after scrolling.
- [ ] A file created in PowerShell 5 with `echo test > utf16.txt` shows its text; line staging is disabled with the hint, staging the whole file works.
- [ ] Graph lines at 125 % Windows scaling look like GitKraken's (corners, width, dashes) and have no gaps.

## 7b. New in 1.2 (M8; Windows required, Linux checked in CI)

- [ ] Identity: on a fresh profile the global identity appears in Preferences → Identities as default; add a second identity, choose it in the staging area ("Committing as …"), commit: author and committer of the new commit are that identity; "Use global identity" removes `user.name`/`user.email` from `.git/config`.
- [ ] Default identity with "Keep the global Git config updated" on: setting another default changes `git config --global user.name`; off: nothing changes.
- [ ] Without any identity (empty global config): the staging area shows "No Git identity set", Commit is disabled with "Choose an identity first".
- [ ] SSH key with a passphrase: choose it in Preferences → Repository → SSH key, fetch an SSH remote: the passphrase prompt appears, the fetch works; "System default" restores the previous behavior; a hand-written `core.sshCommand` is only replaced after "Replace…".
- [ ] External editor VS Code (`code.cmd`): Alt+E, the toolbar button "Editor", the palette and "Open in external editor" on a file in a folder with spaces open VS Code; no console window flashes up.

## 7c. New in M9 (Windows required, Linux checked in CI)

- [ ] Stash conflict: stash a staged change, merge a branch that changes the same lines, Pop: the graph row "A file conflict was found when attempting to apply stash '…'" and the panel title "Applying stash '…'" appear, no error dialog; the conflict view says "Updated upstream" / "Stashed changes"; Stash, Pop and Apply are disabled with the reason.
- [ ] Undo below the commit button (and Ctrl+Z) after that pop: files, staged changes and the stash list are exactly as before (`git status`, `git stash list`); Ctrl+Y applies it again. Edit a conflicted file first: Undo asks before discarding the edit.
- [ ] Resolve the stash conflict and stage it: the panel offers Drop stash / Keep stash; Drop stash removes the stash.
- [ ] Undo of a clean Pop of an older stash (`stash@{1}`): it is back at its position in the list.
- [ ] Discard a conflicted file (context menu) and "Discard conflicted files…" below the commit button after a restart: the confirmation names both sides; Ctrl+Z brings the conflict back.
- [ ] Reset on the HEAD commit with conflicted files: Soft disabled with "HEAD is already at this commit"; Mixed keeps the files and clears the conflicts; Ctrl+Z restores them; Hard likewise.
- [ ] Icons at 110 % and 125 % (Windows scaling and Gitloom zoom): toolbar, left panel headers (the "+" of REMOTE and GITFLOW) and file lists are sharp, not blurry.
- [ ] Left panel order: GITFLOW, LOCAL, REMOTE, STASHES, TAGS, SUBMODULES; GITFLOW is a tree (develop, feature, master, release) like GitKraken.
- [ ] Commit summary counter inside the field at the right edge; yellow at 10 left, red below 0; a long summary never runs under it.

## 7d. New in M10 (Windows required, Linux checked in CI)

- [ ] Start screen: Open a repo, a recent repository, Preferences, Manage identities and the three Resources links work.
- [ ] Clone over HTTPS with credentials (the askpass prompt appears, nothing is stored) and over SSH with a key and passphrase; progress shows; Cancel during "Receiving objects" leaves no folder; a non-empty target is refused; the clone opens in the tab.
- [ ] Start a local repo with README and the VisualStudio `.gitignore`: "Initial commit" exists on the chosen branch; with an empty global identity the files stay uncommitted with the notice.
- [ ] Preferences → General → Default branch name writes `init.defaultBranch`; a new repository uses it.
- [ ] GPG signing with Gpg4win: the secret key is listed, "Sign commits by default" on, a commit asks for the passphrase through pinentry and shows "Signed by …" in the details (or "unverified trust"); a wrong GPG program shows "Signing failed" with the hint.
- [ ] SSH signing with a key in the agent: commit, the details show a signature badge ("key not available" until `gpg.ssh.allowedSignersFile` is set).
- [ ] Commit template: save in Repository → Commit, the next empty commit message is prefilled (summary and description), comments are removed; a global `commit.template` asks before it is changed.
- [ ] Copy commit message prompt from the Staged Files header: preview, size, Copy pastes the whole text.
- [ ] Stash with every stash message preset and a custom template; `git stash list` shows the rendered text; off gives Git's default.
- [ ] External editor per repository: set one in Repository → External editor; Alt+E, the toolbar button and "Open in external editor" use it; "Use global setting" goes back.
- [ ] Support long paths on: `git config --global core.longpaths` is true; a file in a path over 260 characters can be staged. Prune on: a branch deleted on the remote disappears after Fetch. Delete .orig files: the merge tool leaves no `.orig`. Toolbar labels off: icons with tooltips.

## 7e. New in M11 (Windows required, Linux checked in CI)

- [ ] Columns: resize every column incl. Commit message; only that column changes; a double click fits it (Commit message: back to filling); a horizontal scrollbar appears when the table is wider than the window, Shift+wheel and a horizontal touchpad gesture scroll it and the header moves along; the gear menu hides Author/Date/SHA and resets the widths; widths survive a restart.
- [ ] Stashes: dashed square with the stash icon, "WIP on <branch>" in the graph, STASHES and the details; "Stash" without a template writes Git's default message.
- [ ] Preferences → Editor: Consolas (and Cascadia Mono if installed) in the font list and applied to diffs, blame, file history and the conflict view; font size, tab size, line numbers, word wrap and syntax highlighting take effect at once.
- [ ] Syntax highlighting in Hunk, Inline and Split, blame, file history and the conflict view (both columns and the editable output); a multi-line comment is right across hunks; a file over 1 MB shows "Too large for syntax highlighting"; scrolling a wrapped 2 MB diff stays fluid.
- [ ] Left panel: branches before folders in LOCAL, REMOTE, GITFLOW and TAGS; tag folders collapse; the checked-out branch has a check next to its branch icon, also inside a folder.
- [ ] Start screen: the three buttons have one size and the accent color in all themes, the "Ctrl+O" line is readable.
- [ ] Preferences open as a centered window over the dimmed app; × and Esc close it, a click beside it does not, Tab stays inside; a small window shows them full size.
- [ ] The status bar toggles (left end: left panel, right end: details panel) hide and show the panels, in step with Ctrl+J / Ctrl+K; filled icon = shown, outline = hidden, no background; sharp at 125 %; none on the start screen; the toolbar has no toggles.
- [ ] The README screenshot matches the app.

## 7f. New in M12 (Windows required, Linux checked in CI)

- [ ] A click on the selected file (Unstaged, Staged, Conflicted, commit files) deselects it and closes the diff; hovering a file shows only Stage File / Unstage File.
- [ ] Errors appear as notifications at the bottom left with plain-language text, Details and Copy (e.g. push without network, a locked index still asks with Retry and offers "Delete lock & retry", see 7x); info notifications close after a few seconds unless hovered; at most three.
- [ ] Remote menu: "Open on GitHub" for an SSH and an HTTPS GitHub remote opens the repository page; a local remote has no entry; palette "Open remote in browser".
- [ ] Conflict view: "conflict n of N" with ↑/↓ and Alt+↑/↓ (wraps around); headers "Commit <sha> on <branch>" for merge, rebase and cherry-pick.
- [ ] Merge with conflicts: orange graph row, "1 file conflict in working directory · View conflict" on another commit, panel "Merge conflicts detected – Merging … into …", Conflicted and Resolved Files, Mark all resolved (asks when markers remain), Commit and merge / Abort merge; same for rebase (Skip), cherry-pick, revert and a conflicting stash pop; no bar at the top of the tab.
- [ ] Submodules: SUBMODULES lists them with state icons (also 0); Update (single and all) with progress and Cancel; double click opens one in a tab; after a checkout that changes a submodule pointer the "Submodules are out of date" notification offers Update.
- [ ] Undo/Redo: stash, delete stash, rename stash (rename one in the middle of the list, undo, the list is exactly as before), stage/unstage (file, lines, all), mark resolved, pull (fast-forward, merge, rebase), add/remove/rename remote and URL, set/unset upstream, submodule update; each refuses after an outside change.
- [ ] STASHES: names with `/` form folders, "WIP on feature/x" is not split, folders stay collapsed after a restart.
- [ ] Ctrl/Shift+click several local and remote branches and a tag, Delete …: grouped dialog with the checked-out branch skipped, unmerged ones asked again, remote branches deleted with one push per remote (progress), Undo restores the local ones in one step.
- [ ] Palette (Ctrl+P and Ctrl+Shift+P): "Toggle: Word wrap", "Set: Theme › Light", "Preferences: Default branch name" opens the Preferences with the field highlighted; repository entries only with a repository tab.
- [ ] The sparkle button right of "Committing as …" opens the commit message prompt; disabled without staged changes; same size and color as the branch icons in the left panel, enabled and disabled.
- [ ] Open a repository from `\\wsl.localhost\<distro>\…`: notice with "Don't show again", "WSL: <distro>" badge in the recent list, a change made inside WSL appears within a few seconds.
- [ ] A repository owned by another user (e.g. on another drive or after `takeown`): "Git does not trust this repository" with "Trust this repository…"; after confirming it opens and `safe.directory` is in the global Git config.

## 7g. New in M13 (Windows required, Linux checked in CI)

- [ ] On a real Git flow repository (e.g. one with years of deleted feature, release and hotfix branches): turn on "Gitflow layout" in the gear menu; production is the left column, hotfix, release and development follow, features at the right; colors per type; the development column does not move while scrolling. Is it acceptably far left? (verification item of M13)
- [ ] Faded labels at the tips of deleted branches show their names; tooltips on nodes say "from the merge message" or "inferred from the history"; commits only a tag reaches are gray.
- [ ] The palette entry and the Preferences → Repository → Gitflow toggle switch the same setting; it survives a restart; without Git flow the entries say "Initialize Gitflow first"; off, the graph looks as before.
- [ ] Hide a feature branch while the layout is on: the rest keeps its groups.
- [ ] Right click a local branch, a remote branch and a tag in the left panel and on their graph labels: order and labels as in GitKraken (no Checkout for the checked-out branch, remote menu starts with merge entries, "Push v1 to origin"); Create branch here opens the name field at the ref's commit; Reset … to this commit opens Soft/Mixed/Hard; Copy commit sha copies the full sha (the commit's, for an annotated tag).
- [ ] File menus (unstaged, staged, commit details): order as in GitKraken; File blame opens Blame mode (commit file: at that commit); Discard changes on a staged file asks, resets the file to HEAD and Ctrl+Z brings index and working tree back.
- [ ] On Windows with a diff tool set (e.g. WinMerge or Meld): Open in external diff tool on a file in the commit details shows the parent's and the commit's version; the temporary files are gone after closing the tool.
- [ ] Hide a branch, then use Create branch here from its left panel menu: a "Create branch at <branch>" dialog asks for the name; the new branch is created and checked out; Undo deletes it.

## 7h. New in M14 (Windows required, Linux checked in CI)

- [ ] Commit details: "commit: <sha>" centered, a click copies the full sha; the message in a framed box, text selectable; long descriptions scroll in the box.
- [ ] Author block: avatar (also with avatars on), "authored <date>", "committed by" after a rebase of someone else's commit, "Co-authors:" with avatars for `Co-authored-by:` trailers; "parent:" links select and scroll (both parents of a merge).
- [ ] File list: summary per kind, A→Z/Z→A, Path/Tree with Expand all / Collapse all, View all files (unchanged muted, click shows the content); the choice survives a restart.
- [ ] Edit the message of an unpushed commit two commits back, with a merge after it and with staged and unstaged changes: the history keeps its shape and files, the changes stay, the rewritten commit is selected; Ctrl+Z restores the branch, Ctrl+Y redoes. With `commit.gpgSign` on, the rebuilt commits are signed.
- [ ] A pushed commit, a commit of another branch, a commit that another local branch or a tag also contains (the reason names them) and a commit during a merge cannot be edited; hovering says why.
- [ ] Time markers on the graph rows ("just now" … "years ago") where the age changes, readable in Dark and Light; they update after a minute.

## 7i. New in M15 (Windows required, Linux checked in CI)

- [ ] Conflict from a PowerShell-written file: in PowerShell 5 write `"asdf" > readme.md` (UTF-16 LE with BOM), commit it, change it differently on two branches and merge: the conflict view shows the lines, "UTF-16 LE" next to the path; pick lines, **Save and mark resolved**; the file is still UTF-16 LE with BOM and CRLF (e.g. `Format-Hex readme.md` starts with `FF FE`), and the merge commits. The same with a Latin-1 file (ä, ö, ü saved as ANSI) keeps its bytes. A UTF-16 file against a UTF-8 version says "The sides use different encodings (UTF-16 LE, UTF-8)" and offers the whole sides.
- [ ] Preferences → Repository → External editor: choose a tool, then "Use global setting (…)": the picker shows the global entry; the entries name the editor (e.g. "Use global setting (Zed)" for a tool "Zed" with `"C:\…\Zed.exe" {path}`); the full global command is shown below the picker.
- [ ] Gitflow in a repository whose only branch is `trunk`, with Default branch name `trunk2` in Preferences → General: the Gitflow form proposes `trunk2` as production branch; both notes explain the difference.
- [ ] GITFLOW section: hover a feature, release and hotfix row: a flag left of the eye opens the finish dialog; during a merge the flag is muted and its tooltip says why; development and production have no flag.
- [ ] The Gitflow layout shows "Experimental" in Preferences → Repository → Gitflow, "Gitflow layout (experimental)" in the gear menu and "Toggle Gitflow layout (experimental)" in the palette.
- [ ] Narrow the Graph column step by step on a repository with many lanes: every commit stays visible, nodes of lanes that do not fit sit in the last lane in their colors; at the narrowest width all nodes are on one line; a double click on the border fits all lanes again.
- [ ] Commit details: hover the header or the message box of an unpushed commit, click the pencil at the right of the header: the message modal opens (since finding #43, see 7l); a click on the text only selects it; a pushed commit and a stash show the open icon and open the modal read-only with the reason. In the modal the sparkle opens "Commit message prompt for commit <sha>" with that commit's diff (try a merge and the root commit too).
- [ ] Change author: select three unpushed commits (one before a merge), right click → **Change author…**, choose a saved identity and then **Other…**: all three get the new author, author dates unchanged, the merge keeps its second parent; Ctrl+Z restores the branch in one step. With a pushed commit in the selection the entry is disabled and names it. In the message modal the first row reads "Authored by …" with a chevron (first entry "Keep original author"), the sparkle sits at its right end, and the editor looks like the commit panel; changing message and author at once is one undo step "Edit commit".
- [ ] Start screen: the three buttons are light accent tiles with normal text, readable in Dark and Light, hover and press visible.
- [ ] Diff header: Blame, History, change arrows, Hunk / Inline / Split icons, External, Close; the tooltips name the action and its shortcut; Blame opens the blame view (at the commit of a commit diff) and is disabled with a reason for an untracked file and a stash.
- [ ] Minimap in Inline and Split on a long file with changes at the top, middle and end: red and green marks (Split: left and right half), the visible range as a rectangle; click and drag jump there, the mouse wheel over the strip scrolls; no minimap in the Hunk view; scrolling a 20,000-line diff stays smooth.

## 7j. Fixes after M15 (Windows required, Linux checked in CI)

- [ ] Open a diff of `crates/app/src/app.rs` (Hunk, Inline, Split) and its Blame: colors appear within a second, top first; scrolling stays smooth; switching to another file during highlighting shows no stale colors.
- [ ] Change `fn x` to `pub(crate) fn x` and look at the diff in all three modes: only `pub(crate) ` is highlighted stronger; a completely rewritten line has no extra highlight; Dark and Light readable.
- [ ] Preferences → External tools without an open repository: the lists load. Diff tool "VS Code": Ctrl+D on an unstaged, a staged and a commit file opens the right two versions; the temporary files are gone after closing.
- [ ] A tool in Manage tools with a diff command that uses a full path containing spaces (e.g. `"C:\Program Files\WinMerge\WinMergeU.exe" -u -e {local} {remote}`) works as diff tool.
- [ ] Merge tool "VS Code" (or Meld/WinMerge) on a conflicted file: resolve, save, close: the file counts as resolved; closing without saving leaves it conflicted; Gitloom never hangs.
- [ ] Without a diff tool: Ctrl+D shows "No diff tool" with "Define tool…", which opens External tools.

## 7k. Left panel section headers (Windows required, Linux checked in CI)

- [ ] Left panel (Dark and Light, 100 % and 125 %): the six section headers are clearly distinguishable from folder and branch rows.
- [ ] Every visible section, also the first one (GITFLOW, or LOCAL without Git flow), has a hairline above it; collapse all sections: each header sits centered between its two lines (Dark and Light, 100 % and 125 %).
- [ ] Hovering a header shows a light background; clicking collapses/expands; "+" in REMOTE, the GITFLOW start button and the SUBMODULES right-click menu still work.
- [ ] Semibold is visible; if the font has no semibold weight, only color and spacing differ (see task notes).

## 7l. Details panel, message modal and minimum size (Windows required, Linux checked in CI)

- [ ] Commit details (right and pinned to the bottom, Dark and Light, 100 % and 125 %): the panel itself never scrolls; the file list has its own frame and scrollbar; a very long message scrolls inside its box (at most about a fifth of the panel).
- [ ] Header: the hash is at the left; hovering the header or the message shows the button at the right (pencil for an editable commit, otherwise the open icon); nothing jumps when it appears.
- [ ] The button opens the message modal: edit an unpushed commit (Summary counter, Description, "Authored by" menu, sparkle prompt button); Ctrl+Enter saves, Ctrl+Z restores; Esc with changes asks "Discard changes?"; a pushed commit and a stash open read-only with the reason and "Copy message".
- [ ] Tree mode: "Expand all" / "Collapse all" toggles; collapsing one folder switches the label back to "Expand all"; without folders the row is hidden.
- [ ] Status bar: the new button moves the details panel between right and bottom (icon and tooltip follow); the panel toggle icon shows right or bottom; Ctrl+K hides and shows it in both positions; the position survives a restart.
- [ ] Pinned to the bottom: Unstaged Files and Staged Files side by side, commit message and Commit button across the full width; the grey bar between the lists and the message can be dragged and is remembered; Stage all changes, stage/unstage, Amend, Commit and Discard all work.
- [ ] Pinned to the bottom: a diff opens in the center above the panel; the merge, rebase and cherry-pick panels, stash details and a multi-commit selection look sensible.
- [ ] Shrink the window to its minimum (about 1000×670 at 100 % zoom): nothing is cut off or unreachable in either position (graph, details, staging, diff, conflict view); Preferences, Clone, Change author, the message modal and the commit prompt fit; at 125 % and 150 % zoom the window cannot be made smaller than the scaled minimum.
- [ ] Panes cannot be dragged below their minimum widths (left panel, graph, details panel) or heights (graph and panel when pinned).

## 7m. Section lines, staging list frames and dividers (Windows required, Linux checked in CI)

- [ ] Staged and Unstaged lists sit in a frame like the commit details' file list, with the panel at the right and at the bottom, empty and with files; selected and hovered rows are readable in Dark and Light.
- [ ] Scroll the branch tree far down and drag the divider between the left panel and the graph: the tree keeps its position and its scrollbar thumb does not follow the mouse.
- [ ] Scroll the graph far down (and sideways) and drag the divider to the details panel at the right and, with the panel pinned to the bottom, the divider above it: the graph keeps its position.
- [ ] Drag the grey bar between the staging lists and the commit message with long lists: the lists keep their scroll positions.
- [ ] Right next to each divider the scrollbars still work (drag the thumb, click the track).
- [ ] Window at its minimum size (about 1000×670 at 100 % zoom): the staging area shows both frames and the Commit button in both positions, nothing cut off.

## 7n. Language of a file (Windows required, Linux checked in CI)

- [ ] Open the diff of a `project.godot` (or any file with an unknown extension): the status bar shows "Plain Text" and the file is not colored.
- [ ] Click the language in the status bar: the palette lists "Auto Detect", "Plain Text" and the languages; the current entry is marked and selected; typing `ini` filters; Enter applies "INI": the diff (Hunk, Inline, Split) gets colors within a moment and the changed-character emphasis still works.
- [ ] Blame and file history of the same file and its conflict view use the chosen language as well; another file with the same extension is not affected.
- [ ] "Auto Detect" at the top of the list undoes the choice (plain again); "Plain Text" switches the colors off for a file that is normally highlighted.
- [ ] The palette action "Change language mode…" opens the same list; without a file in the center it is disabled and says why.
- [ ] The item is hidden without an open file and when Syntax highlighting is off in Preferences → Editor.
- [ ] Restart Gitloom with the tab open: the choice is still there. Close the tab and open the repository again: the choice is gone and `session.json` has no entry for it.
- [ ] The choice in one repository tab does not change the same path in another tab.
- [ ] Window at its minimum size (about 1000×670): the status bar with the language item, the branch label, the version and the panel buttons fits, nothing overlaps; Dark and Light, 100 % and 125 %.

## 7o. Themes (M16) (Windows required, Linux checked in CI)

- [ ] Preferences → Appearance lists Dark themes (Dusk, Studio Dark, Monokai, Midnight, Warm Dark) and Light themes (Light, Studio Light, Sepia, Daylight, Warm Light) side by side with a color strip each, then System; the current one has a check mark.
- [ ] Choose each of the ten themes and look at: the window, the graph with and without the Gitflow layout (lane and Git flow colors, ref pills, time markers), a diff in Hunk, Inline and Split (added and removed lines, changed-character emphasis), blame and file history, the conflict view, a dialog, a context menu, a toast, the start screen (New Tab) and Preferences. Text and icons are readable everywhere; nothing keeps the old theme's colors.
- [ ] Syntax colors are readable in each theme (open a `.rs`, `.py` or `.json` diff).
- [ ] Light looks exactly as before M16 (Dusk replaced Dark in M18, see 7q).
- [ ] "Set: Theme ›" in the command palette lists the same ten names and System, marks the current one and applies a choice at once.
- [ ] Choose System: the lists "When the system is dark" and "When the system is light" appear and offer only dark or only light themes. Pick e.g. Monokai and Warm Light, then switch the Windows color mode (Settings → Personalization → Colors) while Gitloom runs: the window follows within a moment.
- [ ] Old `settings.json` values still work: `"theme": "light"`, `"system"` and `"classic-dark"` (opens in Dusk).
- [ ] An unknown id (`"theme": "no-such-theme"` in `settings.json`, then start Gitloom): Dusk is used and Preferences → Appearance says "Theme 'no-such-theme' not found, using Dusk."
- [ ] The askpass window (e.g. an HTTPS push that asks for a password) uses the chosen theme; with System it follows the Windows mode and the mapped themes.

## 7p. Theme editor (M17) (Windows required, Linux checked in CI)

- [ ] Preferences → Appearance → **Manage themes…** lists the ten built-in themes with a lock icon and "My themes"; "Edit themes…" in the command palette opens it too.
- [ ] Select a built-in and click **New theme**: "<name> copy" appears under My themes and opens in the editor; Rename… and Delete… stay disabled for built-ins with the reason as tooltip.
- [ ] Edit each color group: a main color (type a hex value, then use the sliders of its swatch), a More color, a lane, a Git flow color, add and remove feature colors (one to four; with one, "All feature branches use this color"), change the syntax theme. An invalid hex value is marked red and not applied.
- [ ] The preview follows every edit while the editor controls and the rest of the window keep the active theme; contrast warnings appear below it.
- [ ] **Derive the other colors from the main colors** changes only the More colors; the hint appears after a main color changed.
- [ ] **Save** writes the file (Open folder shows it), **Save and use** switches to the theme at once, **Revert** restores the saved colors; closing the editor or Preferences with changes asks "Discard changes?".
- [ ] With the theme in use and a Git flow repository in the Gitflow layout: a one-entry feature list colors every feature branch the same.
- [ ] **Export…** the theme, delete it (Delete… asks), then **Import…** the exported file (or import it on a second machine): it comes back. Import it twice: Replace and Keep both work.
- [ ] A hand-written minimal file (see `docs/user/themes.md`) in the themes folder loads after a restart and derives the rest.
- [ ] A broken file in the folder (e.g. `{"name": 1}`) is listed with its reason and the app starts normally.
- [ ] Delete the theme in use: the window falls back to Dusk and Appearance names the missing theme.
- [ ] System with a user theme in the dark or light slot follows the Windows mode.
- [ ] Make a theme whose text equals the background: the preview is unreadable, the warnings list it, Preferences stay readable, and saving still works; choose another theme afterwards.

## 7q. Theme revision (M18) (Windows required)

- [ ] Open the same C# file in Gitloom with Dusk and in Zed with Ayu Mirage side by side: keywords, types, strings, numbers, comments, the current line and the panels have matching colors (tokens colored by Zed's language server may differ, see `docs/user/themes.md`).
- [ ] The same C# file in Gitloom with Studio Dark and in VS Code with Dark+ (Default Dark+): keywords (blue), `using`/`if`/`return` (purple), types (teal), functions (yellow), strings, numbers and comments match; panels and current line look alike.
- [ ] Every built-in shows its new name in Preferences → Appearance and in "Set: Theme ›": Dusk, Studio Dark, Monokai, Midnight, Warm Dark, Light, Studio Light, Sepia, Daylight, Warm Light, in this order.
- [ ] With Gitloom closed, set `"theme"` in `settings.json` to each old id in turn (`dark`, `dark-plus`, `github-dark`, `light-plus`, `solarized-light`, `github-light`, `classic-dark`; also once in `system_dark` / `system_light` with `"theme": "system"`): Gitloom opens in the renamed theme, and after changing any setting the file holds the new id.
- [ ] Preferences has no "Themes" entry in the sidebar; Appearance → **Manage themes…** opens the theme list in the same window with "← Appearance"; the link and Esc go back to Appearance, Esc on Appearance closes Preferences; Esc in the theme editor goes back to the list.
- [ ] Edit a theme without saving, then try each way out (Close, Esc, "← Appearance", another sidebar page, closing Preferences): each asks "Discard changes?" and Cancel keeps the edits.
- [ ] The start screen buttons with Dusk: text readable on idle, hover and press.
- [ ] No old product name (Dark+, Light+, GitHub Dark, GitHub Light, Solarized) anywhere in the UI: Preferences, palette, tooltips, notes.
- [ ] Open a diff in one repository tab, switch to another tab (click, Ctrl+Tab, a new tab's start screen) and back: the graph is shown and the diff is closed; the same for blame and file history. A line staged before the switch is still staged. A conflict view with unsaved picks stays open.

## 7r. History files and visible failures (M19) (Windows required)

- [ ] Two branches that are not merged, one adds `README.md`: check out the other one, click the commit of the first, "Open in external editor" on `README.md`: the editor opens a read-only copy with the commit's content; the info toast names it.
- [ ] A file that exists today with other content: click an old commit that changed it, open it in the editor: the old content shows, not the current one.
- [ ] Click the HEAD commit and open an unchanged file: the real file opens and can be edited. Change that file without saving to the index and open it from HEAD again: the committed version opens as a read-only copy.
- [ ] A commit that deleted a file: the entry is enabled and opens the version before the deletion.
- [ ] File history: select an older entry and open it in the editor: that version opens; for a renamed file the name of that time.
- [ ] A file with CRLF line endings (Windows, `core.autocrlf=true`): the copy has the same line endings as your working tree file.
- [ ] The Unstaged and Staged lists still open the working tree file.
- [ ] The copies are in `%TEMP%\gitloom-view\<commit>\…`; after a restart, copies older than a day are gone.
- [ ] No external editor set: Alt+E, the toolbar button and the palette show "No external editor set" with "Open Preferences"; the file menu entries are disabled with the reason.
- [ ] A custom editor command with a program that does not exist: "Could not start the editor" with the reason; nothing fails silently. The same for a custom terminal command that does not exist.
- [ ] "Open file location" on a file of a commit that is not in the working tree: a toast says so and the nearest folder opens.
- [ ] Disabled menu entries (for example in a file menu, a branch menu) show a reason as tooltip.
- [ ] Stash with a new file: create a new file, stash it (untracked files included), select the stash in the graph and open the file under "Untracked" with "Open in external editor": a read-only copy with the file's content opens, the toast says "as of stash <hash>" with the hash shown in the details header.
- [ ] Stash with a modified file that was staged and then changed again: the file shows in Staged and in Unstaged; each opens its own version (index and working tree). A file deleted in the stash opens as it was before.

## 7s. Editor start and stash diffs (fix after M19) (Windows required)

- [ ] VS Code as external editor: the toolbar button, Alt+E and "Open in external editor" in a file menu open VS Code (no "could not start"). Run `where.exe code` first: it finds `code` and `code.cmd`.
- [ ] Zed as external editor still works.
- [ ] A stash with a modified, staged file, a file changed again after staging and a new (untracked) file: in each of the three parts, "Open in external diff tool" (context menu) and the diff button of the toolbar open the same diff that the internal diff shows.
- [ ] An untracked file in the working tree: the diff button and the menu entry stay disabled, with the reason.

## 7t. Tool list (M20) (Windows required, Linux checked in CI)

- [ ] Start with a fresh settings file (move `settings.json` away): Preferences → External tools shows the three pickers (editor None, diff and merge Use Git config); "Manage tools…" lists only "VS Code" with its three commands.
- [ ] Choose VS Code as editor: Alt+E, the toolbar button and "Open in external editor" in a file menu open VS Code. Choose it as diff tool: Ctrl+D opens the VS Code diff; as merge tool: a conflicted file opens in VS Code's merge editor.
- [ ] New tool "Zed" with open command `zed {path}`: it appears in the editor picker only; add a diff command and it appears in the diff picker too. Duplicate it: the copy is named "Zed copy".
- [ ] Delete a tool that is in use: the confirm names where it is used; afterwards that picker shows None and Alt+E says "No external editor set" with "Open Preferences".
- [ ] Delete "VS Code", restart Gitloom: it stays deleted. "Restore VS Code" brings it back at the top; change its open command, "Restore VS Code" resets it; other entries are untouched.
- [ ] Type a diff command without `{remote}`: a message appears under the field and the entry is missing from the diff picker; fix it and it returns.
- [ ] Preferences → Repository → External editor offers "Use global setting" and the entries; palette "Set: External editor ›" lists the same entries.
- [ ] An older `settings.json` (copy one from before M20 if you have it) opens without a "damaged settings" message; editor and tool selections are empty and can be set again.

## 7u. Editing shared commits (fix after M20) (Windows required)

- [ ] Test repository with `develop` checked out, and `main`, a tag and a feature branch that all contain an older commit: the pencil of that commit opens the message window read-only with "Also contained in main, tag …"; "Change author…" is disabled with "<sha>: Also contained in …"; nothing changes in the graph.
- [ ] Select two commits of which only one is shared: "Change author…" is disabled with the reason of the shared one.
- [ ] A few commits that only the checked-out feature branch contains, one of them with a merge after it: message and author can be changed; the graph shows one history without duplicate rows; Ctrl+Z and Ctrl+Y work.
- [ ] Create a tag on that commit and try again: refused, the tag is named. Delete the tag: it works again.
- [ ] More than three refs contain a commit: the reason shows three names and "and N more".
- [ ] A pushed commit that another branch also contains still says "Already pushed to …".
- [ ] With a stash on the newest commit (WIP): change the commit before it. The stash row has no line to a missing base, a note says that the base commit is no longer in the history, and Apply and Pop still work.
- [ ] A stash on a commit that stays in the history keeps its dashed line.
- [ ] The commit menu entry "Edit commit message" (interactive rebase of a commit after the last merge) behaves as before.

## 7v. Selection in the left panel (fix after M20) (Windows required, Linux checked in CI)

No GitKraken items (finding #59; the multi-selection is a Gitloom extension, M12-11).

- [ ] Click a branch in LOCAL: the graph jumps to its commit and the row shows the selection background, also as the only selected row. Click another branch, a remote branch and a tag: each replaces the selection and the graph jumps.
- [ ] Ctrl+click two more rows: both join the selection and the graph jumps to each one as it is added.
- [ ] Ctrl+click a selected row: it is no longer selected and the graph stays where it is. Ctrl+click the last selected row: nothing is selected.
- [ ] Shift+click: all visible rows from the last plain or Ctrl click to the clicked row are selected (rows in collapsed folders are left out) and the graph jumps to the clicked row.
- [ ] Select the checked-out branch: it keeps its check, the background is the selection color; deselected it shows its usual highlight again.
- [ ] Select two branches and a tag, right click one of them, "Delete 3 branches and tags…": the dialog lists every ref by name; Cancel. "Hide in graph" hides all selected branches.
- [ ] In every built-in theme (Preferences → Appearance), dark and light: hover, selection, selection under the pointer (slightly stronger) and the checked-out highlight can be told apart, and the text stays readable on each.

## 7w. Opening a folder that is not a repository (fix after M20) (Windows required, Linux checked in CI)

Finding #60. The GitKraken item is in section 8 (not blocking).

- [ ] (a) Open a folder with some files that is not in any repository (e.g. `C:\Users\<you>\Dev\test`): "Not a Git repository: <path>" with "Retry" and "Initialize repository here…", no "Repository found" line. "Initialize repository here…" opens the init dialog with the folder's name and its parent folder; nothing is created before Create. After Create the repository opens in the same tab (no second tab, no error tab left); the folder's files are still there and untracked, an existing `README.md` is unchanged.
- [ ] (b) Open a subfolder of a repository (Ctrl+O, the path field and `gitloom <subfolder>`): the message shows, then "Repository found in <full path of the repository>" with "Open <name>" and "Initialize repository here…"; nothing opens by itself. "Open <name>" opens the repository in the same tab. Open the subfolder again and choose "Initialize repository here…": the dialog offers exactly the subfolder (a nested repository).
- [ ] (c) With that repository already open in a tab, open the subfolder in a new tab and click "Open <name>": the existing tab is focused, the error tab is gone, no second tab of the repository.
- [ ] (d) Type a path that does not exist: "Not found: <path>" with "Retry" only, no init or open buttons.
- [ ] (e) A subfolder of a linked worktree (`git worktree add ..\wt`, then open `..\wt\docs`): "Repository found in …\wt"; "Open wt" opens the worktree. The worktree folder itself opens directly.
- [ ] A folder on a network drive (if available): the message shows at once with "Retry" and init; the "Repository found" line may appear a moment later, the window stays responsive.

## 7x. Deleting an orphaned lock file (fix after M20) (Windows required, Linux checked in CI)

Finding #61. The GitKraken item is in section 8 (not blocking).

- [ ] Create `.git/index.lock` by hand (an empty file), stage something and commit: "Commit failed" with the lock's path, "Lock file created … ago" and Close, Delete lock & retry, Retry (Retry is the default for Enter).
- [ ] While a Git process runs (e.g. `git log` waiting in its pager in a terminal, or `git gc` in a large repository), open the dialog again: "Delete lock & retry" is disabled and its tooltip names the process and its PID. Quit the process, Close, try again: the button is enabled.
- [ ] Without a running Git process: the click deletes the file and the commit goes through; the dialog closes.
- [ ] Keep the lock file open in another program (Windows, e.g. an editor that locks the file, or `PowerShell: $f = [IO.File]::Open('.git\index.lock', 'Open', 'Read', 'None')`): an error notification "The lock file could not be deleted: …" with details; the dialog stays open.
- [ ] The maintainer's case: `.git/HEAD.lock` by hand, check out another branch ("Checkout <branch> failed"), "Delete lock & retry": the checkout goes through. Also a ref lock: `.git/refs/heads/<branch>.lock`, then rename or move that branch.
- [ ] Nothing outside `.git` is ever deleted (paths outside, `..`, symbolic links and folders are refused in unit and integration tests of `git_core::lockfile`; nothing to do by hand).

## 7y. Folder button in the toolbar (finding #62) (Windows required, Linux checked in CI)

- [ ] The toolbar shows Terminal, Editor (with an editor set), Folder and the gear in this order; without an editor: Terminal, Folder, gear.
- [ ] Folder opens Explorer in the repository's folder; the tooltip says "Open this repository in the file manager (Alt+O)".
- [ ] With "Show toolbar labels" off and in a narrow window (icons only) the button is there and its tooltip names it; nothing is cut off at the minimum window size.
- [ ] During a running operation (e.g. a merge with conflicts) the button still works.

## 7z. Graph column widths per repository (finding #63) (Windows required, Linux checked in CI)

- [ ] Open two repositories, narrow the Graph column in the first: the second is unchanged, also after switching back and forth.
- [ ] Change widths in both, restart Gitloom: each repository has its own widths again.
- [ ] Close a tab and open the repository again: its widths are kept.
- [ ] Open a repository never resized before: default widths, all lanes visible.
- [ ] "Reset column widths" in one repository leaves the other unchanged.
- [ ] Hiding Author in one repository hides it in all.

## 7za. Context menu look (finding #64) (Windows required, Linux checked in CI)

- [ ] Preferences → Appearance → "Names in context menus": the default is Colored; the sample line changes with Plain, Colored and Pills; the choice survives a restart.
- [ ] Colored: right click a local branch pill: its name inside "Merge … into …", "Rebase … onto …", "Delete …" is bold in the lane color of the graph, without a frame. Pills: same names as pills with a frame. Plain: ordinary text.
- [ ] The same in the remote branch, tag (yellow), commit, sidebar and drop menus (drag a branch onto another).
- [ ] The checked-out branch has the check icon in every style.
- [ ] Merge, Rebase, Checkout, Fast-forward, Cherry-pick, Revert, Reset, Delete and Stash pop/drop have an icon in a column on the left; labels stay aligned; shortcuts stand alone on the right.
- [ ] Reset, Delete, Drop stash and Discard are drawn in the danger color in every style, also when disabled (dimmed, tooltip names the reason).
- [ ] File menus (unstaged, staged, commit files, stash files, file history): Stage/Unstage, Discard (red), Open in external editor, Open in external diff tool, File blame, File history and Open file location have the icons of the toolbar, hover buttons and diff header; Copy file path and Ignore have none.
- [ ] Right click a file in Unstaged and press S: the file is staged and the menu closes; U in a Staged menu unstages; a key that no entry shows does nothing; Esc, arrows and Enter work as before.
- [ ] A disabled entry with a shown shortcut: the key shows the reason instead of doing nothing.
- [ ] A hidden branch or one beyond the loaded commits: fallback color, no crash.
- [ ] A long branch name does not wrap: "…" with the full text as tooltip, in all three styles.
- [ ] Dusk, Studio Dark, Light and Sepia: Colored names and pill texts are readable.
- [ ] Manage themes…: the preview pills use the lane colors of the edited theme.
- [ ] Zoom 125 % and 150 %: menus stay inside the window.

## 7zb. HEAD highlight in the graph (finding #65) (Windows required, Linux checked in CI)

- [ ] The pill of the checked-out branch looks as before (outline, light fill, check mark); no pill is solid or bold.
- [ ] The commit node of the checked-out branch has a ring in the lane color with a visible gap; the ring is exactly as thin as the lane lines; with an avatar there are two rings.
- [ ] Check out another branch: the highlight moves with it, also after commit, merge and undo.
- [ ] A merge commit as HEAD (merge feature into develop): small ring around the merge point.
- [ ] Detached HEAD (check out a commit): the "HEAD" pill looks as before, the commit has the ring.
- [ ] Select and hover the HEAD row: the ring stays visible; stash nodes and the WIP row never have a ring.
- [ ] Narrow the Graph column until the lanes overflow: no ring is cut off or drawn without its node.
- [ ] Dusk, Studio Dark, Light and Sepia: the ring is readable; Manage themes… preview shows the ring.
- [ ] Context menus (also "Pills" style) look as before.
- [ ] Zoom 125 % and 150 %: the ring is not cut off by the row.

## 7zc. Avoid crossing lines in the Gitflow layout (finding #66) (Windows required, Linux checked in CI)

- [ ] Without the Gitflow layout the graph looks exactly as before; "Avoid crossing lines" is disabled with the reason "Requires the Gitflow layout" in the gear menu, in Preferences → Repository → Gitflow and in the command palette.
- [ ] With the Gitflow layout on, the option is on by default; turning it off and on again redraws the graph without reloading the history.
- [ ] On a Git flow repository with several feature branches open at the same time: with the option on, short branches lie inside and longer ones outside; fork and merge arcs cross fewer lines than with it off.
- [ ] Every commit and every edge is still there (compare the commit count and a few merges with the option on and off).
- [ ] The Graph column is not much wider than before; narrowing it still shows the overflow slot correctly.
- [ ] The choice is remembered per repository (close and reopen the tab, another repository keeps its own setting).
- [ ] Scrolling a long history stays smooth.

## 7zd. Ref menu order and expanded ref pills (findings #67, #68) (Windows required, Linux checked in CI)

- [ ] Right click a local branch that is not checked out (graph pill and left panel): **Checkout `<branch>`** first, **Create branch here** below it, then a separator; Pull/Push/upstream, then merge and rebase follow.
- [ ] Right click a remote branch: Checkout and Create branch here first, separator, then "Fast-forward `<local>` to `origin/<local>`" (when possible), merge and rebase.
- [ ] Right click a tag: Create branch here first, separator, then Push, merge and rebase.
- [ ] Right click the checked-out branch: no Checkout entry; Create branch here first, then a separator.
- [ ] Disabled entries (e.g. during an operation) keep their place and show their reason; icons, red entries and names look as before.
- [ ] A row with two refs (e.g. a branch and a remote branch of another name): hovering the cell or "+1" opens a list below the row with both as pills (lane color, check mark of HEAD, cloud icon of combined pills with its tooltip); moving the pointer from the cell into the list keeps it open; leaving both closes it.
- [ ] Double click the remote entry in the list: it is checked out (tracking branch, or the existing local branch of that name).
- [ ] Right click the remote entry in the list: the menu of that remote branch, not of the first pill. Dragging an entry onto another branch offers the drop menu.
- [ ] Esc closes the list; scrolling the graph and selecting another row close it too.
- [ ] Click "+N": the list stays open when the pointer leaves; a click elsewhere or Esc closes it.
- [ ] A row with one ref looks and behaves as before (no "+N", no list).
- [ ] A row near the right window edge (narrow window, long names): the list stops at the window edge; a row near the bottom opens its list above.
- [ ] A commit with many refs: the list is limited in height and scrolls.

## 8. GitKraken verification (answers adjust code or UX-PARITY)

Compare in a current GitKraken and write the answer next to each item:

- [ ] Drag and drop of a branch onto a branch that is **not checked out**: are merge/rebase entries disabled, or does GitKraken check out automatically? (Gitloom: disabled with "Check out <branch> first".)
- [ ] Interactive rebase list order: newest commit on top or at the bottom? (Gitloom: newest on top.)
- [ ] Commit search: does GitKraken dim non-matching commits or filter them out? (Gitloom: dims.)
- [ ] Can the checked-out branch be hidden? (Gitloom: no.)
- [ ] File history and blame layout: list left / diff right, blame as a mode of the history view? (Gitloom: History / Blame toggle in one view.)
- [ ] Command palette sub-lists (checkout branch, open repository): same structure and Backspace behavior?
- [ ] Wording of the empty cherry-pick dialog ("Skip" / "Commit empty").
- [ ] M15: what does GitKraken draw when the Graph column is a little narrower than its lanes (not at the minimum)? (Gitloom: the nodes of the lanes that do not fit sit in the last lane.)
- [ ] M15: does GitKraken's GITFLOW section show hover buttons, e.g. finish? (Gitloom: a flag.)
- [ ] M15: does GitKraken show the diff minimap in the Hunk view too? (Gitloom: Inline and Split only.)
- [ ] M15: which icons (or text) does GitKraken use for Blame and History in the diff header? (Gitloom: `file-user` and `history`.)
- [ ] M15: can GitKraken change the author of a commit (context menu or details)? (Gitloom: yes, for unpushed commits.)
- [ ] Fix/sidebar-section-headers: how does GitKraken 7.5.2 style the left panel section headers (color, weight, separators)? (Gitloom: full text color, semibold, hairline and extra space above every section but the first.)
- [x] M14: what does the icon at the right of GitKraken's details header do? Answered 2026-11-19: Pin to bottom (Gitloom: status bar button, finding #44).
- [ ] Fix after M15 (#44): where does GitKraken open the diff when the details panel is pinned to the bottom? (Gitloom: in the center above the panel.)
- [ ] Fix after M15 (#44): is the pin per repository or global in GitKraken? (Gitloom: global.)
- [ ] Fix after M15 (#44): does GitKraken show the grey splitter between the file lists and the commit message when the panel is on the right? (Gitloom: only at the bottom.)
- [ ] Fix after M15 (#45): what is GitKraken's minimum window size? (Gitloom: about 1000×670 at 100 % zoom.)
- [ ] Finding #60: when opening a folder that is not a repository (also a subfolder of one), does GitKraken offer the enclosing repository or to initialize one? (Gitloom: both, after a click.)
- [ ] M18-06 (#52): does GitKraken close the diff when switching tabs? (Gitloom: yes, also blame and file history; a conflict view with unsaved work stays.)
- [ ] Finding #61: does GitKraken offer to delete an orphaned `index.lock` or `HEAD.lock` (and does it check for running Git processes)? (Gitloom: "Delete lock & retry", disabled while a Git process runs.)
- [ ] Finding #63: does GitKraken keep graph column widths per repository or globally?
- [ ] Finding #65: how does GitKraken 7.5.2 mark the checked-out branch and its commit in the graph? (Gitloom: halo ring around the commit node, as wide as the branch lines; the pill keeps its normal look.)
- [ ] Finding #68: how does GitKraken 7.5.2 show several refs on one commit, and how does it expand them (hover, click)? (Gitloom: first pill and "+N"; hovering lists all as full pills, a click on "+N" pins the list.)
