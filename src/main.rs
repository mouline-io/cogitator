use std::{
    env, fs,
    io::{self, IsTerminal},
    os::unix::{fs::PermissionsExt, process::CommandExt},
    path::PathBuf,
    process::{Command, ExitCode},
};

const HELP: &str = "Cogitator · local coding sessions
“From the moment I understood the weakness of my code, I prompted.”

  cog start <claude|opencode|codex> NAME [DIRECTORY]
  cog ls [--memory]
  cog peek NAME
  cog attach NAME
  cog stop NAME

Detach with Ctrl-b then d. Stop closes the terminal and can discard unsaved input.";

fn tmux() -> Command {
    let mut cmd = Command::new("tmux");
    cmd.env_remove("TMUX")
        .env_remove("TMUX_PANE")
        .args(["-L", "cogitator-v0", "-f", "/dev/null"]);
    cmd
}

fn output(cmd: &mut Command, listing: bool) -> Result<String, String> {
    let out = cmd
        .output()
        .map_err(|err| format!("cannot run tmux ({err})"))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let message = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if listing
        && (message.starts_with("no server running on ")
            || (message.starts_with("error connecting to ")
                && message.ends_with("(No such file or directory)")))
    {
        return Ok(String::new());
    }
    Err(if message.is_empty() {
        format!("tmux {}", out.status)
    } else {
        message
    })
}

fn validate(name: &str) -> Result<(), String> {
    if name.is_empty()
        || name.len() > 32
        || !name.starts_with(|c: char| c.is_ascii_alphanumeric())
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("use 1–32 letters, digits, - or _ starting with a letter or digit".into());
    }
    Ok(())
}

fn executable(tool: &str) -> Result<PathBuf, String> {
    if !matches!(tool, "claude" | "codex" | "opencode") {
        return Err("choose claude, codex or opencode".into());
    }
    env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .map(|p| p.join(tool))
        .filter(|p| p.is_absolute())
        .find(|p| {
            p.metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
        .ok_or_else(|| format!("{tool} missing from PATH. Install it and sign in first."))
}

fn start(tool: &str, name: &str, dir: &str) -> Result<(), String> {
    validate(name)?;
    let path = fs::canonicalize(dir).map_err(|e| format!("cannot open directory ({e})"))?;
    if !path.is_dir() {
        return Err("expected a directory".into());
    }
    let program = executable(tool)?;
    // Pass the directory as cwd to avoid tmux format expansion in -c.
    // Keep argv separate. A single argument would make tmux use a shell.
    output(
        tmux()
            .current_dir(path)
            .args([
                "start-server",
                ";",
                "set-option",
                "-g",
                "history-limit",
                "256",
                ";",
                "new-session",
                "-d",
                "-s",
                name,
                "-n",
                tool,
                "-x",
                "100",
                "-y",
                "30",
            ])
            .args(["--", "/usr/bin/env", "--"])
            .arg(program),
        false,
    )?;
    println!("Started {name} · {tool}\n  cog attach {name}");
    Ok(())
}

fn list() -> Result<(), String> {
    const FORMAT: &str = "#{session_name}\t#{window_name}\t#{?session_attached,attached,detached}\t#{pane_current_path}";
    let read = || output(tmux().args(["list-sessions", "-F", FORMAT]), true);
    let rows = match read() {
        // The final session can exit between connecting and listing.
        Err(e) if e == "server exited unexpectedly" => {
            std::thread::sleep(std::time::Duration::from_millis(30));
            read()?
        }
        result => result?,
    };
    if rows.is_empty() {
        println!("No sessions. Try  cog start codex demo");
        return Ok(());
    }
    let tty = io::stdout().is_terminal();
    if tty {
        println!(
            "\x1b[1;33mCogitator\x1b[0m  ·  {} running\n",
            rows.lines().count()
        );
    }
    println!("{:<20} {:<12} {:<10} DIRECTORY", "SESSION", "TOOL", "STATE");
    for row in rows.lines() {
        let mut cols = row.splitn(4, '\t');
        if let (Some(name), Some(tool), Some(state), Some(path)) =
            (cols.next(), cols.next(), cols.next(), cols.next())
        {
            println!("{name:<20} {tool:<12} {state:<10} {path}");
        }
    }
    if tty {
        println!("\n  cog attach NAME    ·    Ctrl-b d to detach");
    }
    Ok(())
}

fn run(args: &[String]) -> Result<(), String> {
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] | ["ls"] => list(),
        ["ls", "--memory"] => {
            list()?;
            let status = fs::read_to_string("/proc/self/status")
                .map_err(|_| "memory reporting requires Linux procfs")?;
            let hwm = status
                .lines()
                .find_map(|s| s.strip_prefix("VmHWM:"))
                .ok_or("missing VmHWM")?;
            eprintln!(
                "cog peak RSS {} KiB",
                hwm.split_whitespace().next().ok_or("empty VmHWM")?
            );
            Ok(())
        }
        ["help" | "-h" | "--help"] => {
            println!("{HELP}");
            Ok(())
        }
        ["start", tool, name] => start(tool, name, "."),
        ["start", tool, name, dir] => start(tool, name, dir),
        [action @ ("attach" | "peek" | "stop"), name] => {
            validate(name)?;
            // tmux otherwise accepts an unambiguous prefix, including on kill-session.
            let target = format!("={name}");
            match *action {
                "attach" => Err(format!(
                    "cannot attach ({})",
                    tmux().args(["attach-session", "-t", &target]).exec()
                )),
                "peek" => {
                    print!(
                        "{}",
                        output(
                            tmux().args(["capture-pane", "-p", "-t", &format!("{target}:")]),
                            false
                        )?
                        .trim_end()
                    );
                    println!();
                    Ok(())
                }
                _ => {
                    output(tmux().args(["kill-session", "-t", &target]), false)?;
                    println!("Stopped {name}");
                    Ok(())
                }
            }
        }
        _ => Err(HELP.into()),
    }
}

fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("cog · {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_have_no_tmux_target_syntax() {
        for bad in [
            "",
            "-a",
            ".",
            "$1",
            "name:1",
            "name;",
            "a b",
            "=exact",
            "*",
            &"a".repeat(33),
        ] {
            assert!(validate(bad).is_err(), "{bad}");
        }
        for good in ["a", "1", "ui-1_a", &"x".repeat(32)] {
            assert!(validate(good).is_ok())
        }
    }
}
