# Troubleshooting

## Git not found or too old

Gitloom needs `git` 2.34 or newer on the `PATH`. Without it, a notice explains the reason and all write actions are disabled (browsing still works). Install Git (on Windows: Git for Windows), make sure `git --version` works in a new terminal, then restart Gitloom.

## Credentials

Gitloom uses Git's own credential handling:

- **HTTPS:** a configured credential helper (Git Credential Manager on Windows and macOS, `libsecret` or `store` on Linux) answers first. Otherwise Gitloom asks for user name and password or token in a small window. Many hosts (GitHub, GitLab) need a personal access token instead of the password.
- **SSH:** ssh-agent answers first. A passphrase-protected key without an agent opens Gitloom's prompt; unknown host keys ask Yes/No.
- The prompt window is Gitloom itself started by Git as `GIT_ASKPASS` / `SSH_ASKPASS`; Esc or Cancel aborts the operation.

If authentication fails, the error dialog shows Git's output with a hint; with a key chosen in Preferences → Repository → SSH key it names that key. An environment variable `GIT_SSH_COMMAND` set outside Gitloom wins over that setting, as it does for `git` itself. Check the remote URL (right click the remote → Edit URL), your token's permissions and `ssh -T git@<host>`.

## An operation fails because of a lock

Another Git process (an IDE, a terminal, a crashed tool) holds `index.lock`, `HEAD.lock` or a ref lock. The dialog shows the lock file's path and how old it is. Finish or close the other program and choose **Retry**. If a crashed program left the file behind, choose **Delete lock & retry**: Gitloom deletes the lock file and runs the operation again. It never deletes a lock on its own, and the button stays disabled (the tooltip says why) while any Git process is running on your computer or Gitloom is still busy in that repository; only `*.lock` files inside the repository's `.git` folder are ever deleted. If the file cannot be deleted, for example because another program holds it open, a message says why and the dialog stays open.

## "Git does not trust this repository"

Git refuses to work in a repository whose folder belongs to another user ("detected dubious ownership"), for example on a shared drive, an external disk or a WSL folder opened from Windows. Gitloom shows this in plain words with **Trust this repository…**: after you confirm, it adds the folder to `safe.directory` in your global Git config (exactly what Git's own message suggests) and opens the repository. Only trust folders you know. To undo it, remove the `safe.directory` line from the global Git config.

## Repositories inside WSL

A repository opened from Windows through `\\wsl$\<distro>\…` or `\\wsl.localhost\<distro>\…` works, but slowly: Gitloom uses Windows Git, which reads every file over the network share and can see file modes and line endings differently from the Git inside WSL. A notice in the tab says so (**Don't show again** hides it for that repository); recent repositories inside WSL show a "WSL: <distro>" badge. Changes are detected by checking every 2 seconds, since Windows does not report changes in WSL folders reliably. A WSL mode that runs Git inside WSL is planned after 1.0.

## External tools

- **Diff and merge tools** are the tools of your list (Preferences → External tools → **Manage tools…**) or those Git knows (`git difftool --tool-help`). If none is chosen, pick one in Preferences → External tools. Gitloom waits for the tool and refreshes when it closes. Only graphical tools work; terminal tools such as `vimdiff` get no window.
- **External editor (Alt+E):** "Could not start <tool>" with "The program was not found" means the command was not found: open Preferences → External tools → **Manage tools…** and use the full path in the tool's open command, e.g. `"C:\Users\<you>\AppData\Local\Programs\Microsoft VS Code\bin\code.cmd" {path}`, or make sure the program is on `PATH`.
- **The diff tool shows an empty or missing file:** the tool returned before you closed it (for example a launcher that hands the files to a window that is already open), and Git deleted the temporary versions. Add the tool's wait option to the diff and merge commands (VS Code and Zed: `--wait`) or use a tool that stays open; Gitloom cannot detect this.
- **"Nothing happens when I open a file"** no longer happens: every launch that fails shows a message at the bottom left. "No external editor set": choose one with **Open Preferences**. "Could not start the editor / the terminal / the file manager", "Could not open the link": the program was not found or may not run; **Details** shows the system's error. "Opened a read-only copy": the file of a commit opened as a copy (see the daily workflow guide). "Could not open <file>" with "The file is not in commit <sha>": the file did not exist in that commit (e.g. a merge entry of the file history). "Not in the working tree": Open file location showed the nearest folder instead.
- **"This file is not a program Windows can run"**: the editor or terminal command names a file Windows cannot start, for example a script without an extension. Use the launcher with `.exe` or `.cmd` (VS Code: `code.cmd`); a name without an extension such as `code` already finds `code.cmd`.
- **Actions that cannot run** (an operation in progress, Git missing, nothing staged, …) show a yellow message with the reason; disabled menu entries show the reason as tooltip.
- **Terminal (Alt+T):** if no terminal is found or the wrong one opens, set a command in Preferences → External tools, e.g. `wt -d {path}` (Windows Terminal), `open -a iTerm {path}` (macOS) or `konsole --workdir {path}` (Linux).

## The folder dialog does not open (Linux)

The native dialog needs a running XDG desktop portal. Without it (minimal window managers, WSL), type the path into the field on the start screen.

## Gitloom closed unexpectedly

On the next start the status bar says "Gitloom closed unexpectedly" with **Open report folder** and **Copy report**. Please open an [issue](https://github.com/a-denisov-psb/gitloom/issues) with the report (check the message line for paths you do not want to share). Reports are only stored locally; the newest 20 are kept.

## Graphics problems

If the window stays black or rendering fails (old GPU drivers, virtual machines, remote desktops), start Gitloom with the software renderer: set the environment variable `ICED_BACKEND=tiny-skia`.

## Reset settings

Close Gitloom and delete `settings.json` (preferences) or `session.json` (tabs, recent repositories) from the config folder listed in [Settings](settings.md#files-on-disk).
