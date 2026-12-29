# Cogitator · `cog`

> From the moment I understood the weakness of my code, I prompted.

One local terminal controller for Claude Code, OpenCode and Codex. Start a named session, detach, check its screen and come back to the same running process.

[Interactive mockup](docs/features/sessions/mockup.html) · [Desktop](docs/features/sessions/desktop.png) · [Phone](docs/features/sessions/phone.png)

## Try it offline

The browser mockup uses fictional data. The terminal demo exercises the Rust binary with interactive shell fixtures and a private tmux server. No model accounts needed.

```sh
cargo build --release --offline
./demo
```

If the release binary is already built, run `./demo` directly. Choose `parser`, type a message, press Ctrl-b then d, and choose `parser` again. The same PID should respond. Press Enter at the session chooser to close the demo.

## Use installed tools

Linux prototype. Tested with tmux 3.7b and Rust 1.97.1. No Cargo dependencies. Start in a trusted working directory from a regular terminal. Install and sign in to each tool you want to use first. The following commands start actual tools under your account.

```sh
export PATH="$PWD/target/release:$PATH"
cog start claude parser .
cog start opencode search .
cog start codex docs .
cog ls --memory
cog peek parser
cog attach parser
```

Detach with **Ctrl-b** followed by **d**. To end a session, quit inside the tool or use `cog stop parser`. Stop closes that terminal immediately and can lose unsaved work. Session names take 1–32 ASCII letters, digits, underscores or hyphens, starting with a letter or digit.

Cogitator uses a separate tmux server named `cogitator-v0`, with no user tmux configuration. There is no Rust daemon. Attach replaces the CLI process with a tmux client. The server keeps 256 scrollback lines per new pane and exits with its last session. All tools run with the local user's privileges and share the server's initial environment. Close every session before changing accounts or environment. Use separate project directories for concurrent edits.

Only sessions started here are managed. The prototype has no reboot recovery, remote control, semantic activity tracking or persistent transcript store. Start confirms terminal creation. A CLI that immediately exits can disappear before attach. Native tools can still save their own histories. Installed-agent compatibility and memory consumption remain to be tested with real workloads.

## Repeat the tests

```sh
cargo test --offline
cargo test --release --offline -- --include-ignored --nocapture
```

The release command includes the memory regression. Linux integration tests use `/usr/bin/tmux`, `/usr/bin/script`, `mktemp`, procfs and local Unix sockets. Each lab has a private home, scratch directory and PATH containing only fixture executables and test links. The tests send real keystrokes in a pseudo-terminal. They verify two attach cycles with the same process, exact targeting, independent servers, directory handling, tool exit, missing executables and bad input.

The optional browser test uses Node, Playwright Core (tested with 1.66.1) and Chromium. With `playwright-core` available to Node, run `CHROMIUM=/path/to/chromium node tests/mockup.cjs`. Set `SHOTS` to an existing directory to save screenshots. Tests cover session switching, messages, detach, invalid names, start, cancel, stop, empty state, reset and memory details at 1360 and 390 px.

## Memory regression test

Measure the controller and shared terminal server independently. The synthetic agents run in 100 × 30 terminals. Each prints two bursts of 3,000 lines. The test samples tmux at 1, 10 and 50 idle sessions, after each burst and after closing 49 sessions. It checks that the host exits when the final session closes.

The Rust process reports its own peak resident memory from Linux VmHWM. The test reads resident and proportional memory for the server from smaps_rollup. Neither figure includes agent processes. The server can retain allocations until the last session exits.

The provisional limits for this workload are 4 MiB for the list command, 128 KiB average growth per additional idle session, 24 MiB for the host after each burst and 2 MiB additional growth on the second burst. Results may vary across systems.

## Contributing safely

This repository is public. Use synthetic examples and fixtures. Keep personal details, credentials, session transcripts, private paths, logs and real project data out of commits, issues and pull requests.

## License

This project is licensed under the [Apache License, Version 2.0](LICENSE). Separately installed tools retain their own licenses.
