###CONTEXT

####Repository: 

A Rust application for Windows (screen-time-manager) designed to track a child's screen time. It features an on-screen timer, locks the system when the time limit is reached, includes a Telegram bot (built with `teloxide`), stores settings in an SQLite database, and utilizes the `windows` crate.
Releases are built via GitHub Actions (`.github/workflows/release.yml`) whenever code is pushed to the `release` branch.
Compilation can be verified on macOS using `cargo xwin check --target x86_64-pc-windows-msvc` (assuming `cargo-xwin` and `llvm` are installed).
If `build.rs` fails during resource compilation, it is an environment-related issue; do not modify `build.rs`—report the problem instead.
It is not possible to run the executable or tests on this machine.

####PROJECT PRINCIPLE: 

The application does NOT read data from other programs (such as window contents, titles, URLs, processes, or any other application data).
Its sole purpose is time tracking. Do not add any functionality that violates this principle.

####GENERAL RULES

- Complete tasks in order, using separate, small commits for each (prefixed with "feat:" or "fix:"). Do not modify unrelated code.
- For all UI and Telegram-related strings, provide keys in EN, DE, and RU simultaneously (the key sets in `src/i18n.rs` must match).
- Extract pure logic into functions that do not interact with the WinAPI, and write unit tests for them. Since these tests cannot be run on macOS, ensure they at least compile (using `cargo xwin check --tests --target x86_64-pc-windows-msvc`); they will be executed in the CI pipeline (see Task 0).
- After completing each task, run `cargo xwin check --target x86_64-pc-windows-msvc`. If any part cannot be verified without a live Windows environment, list those items explicitly at the end.
- The settings window is already quite tall (its height is significant when using 125% scaling); do not increase its height by more than ~30 px.