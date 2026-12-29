//! Each scenario has its own home, PATH and tmux socket directory.
//! Run with cargo test and cargo test --release -- --ignored --nocapture.
use std::{
    fs::{self, Permissions},
    io::Write,
    os::unix::fs::{symlink, PermissionsExt},
    path::PathBuf,
    process::{Command, Output, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

const COG: &str = env!("CARGO_BIN_EXE_cog");
const TOOLS: [&str; 3] = ["claude", "codex", "opencode"];

struct Lab(PathBuf);
impl Lab {
    fn new() -> Self {
        let out = checked(Command::new("mktemp").args(["-d", "/tmp/cog-test.XXXXXXXX"]));
        let lab = Self(PathBuf::from(out.trim()));
        symlink("/usr/bin/tmux", lab.0.join("tmux")).unwrap();
        symlink(COG, lab.0.join("cog")).unwrap();
        for tool in TOOLS {
            let p = lab.0.join(tool);
            fs::write(&p, include_str!("agent.sh")).unwrap();
            fs::set_permissions(p, Permissions::from_mode(0o700)).unwrap();
        }
        lab
    }
    fn cmd(&self, exe: &str) -> Command {
        let mut c = Command::new(exe);
        c.env_clear()
            .current_dir(&self.0)
            .env("HOME", &self.0)
            .env("PATH", &self.0)
            .env("SHELL", "/bin/sh")
            .env("TERM", "xterm-256color")
            .env("TMUX_TMPDIR", &self.0)
            .env("LC_ALL", "C.UTF-8");
        c
    }
    fn cog(&self, args: &[&str]) -> String {
        checked(self.cmd(COG).args(args))
    }
    fn rejects(&self, args: &[&str]) -> String {
        let o = self.cmd(COG).args(args).output().unwrap();
        assert!(!o.status.success(), "unexpected success {args:?}");
        String::from_utf8(o.stderr).unwrap()
    }
    fn tmux(&self, args: &[&str]) -> String {
        checked(self.cmd("tmux").args(["-L", "cogitator-v0"]).args(args))
    }
    fn send(&self, name: &str, msg: &str) {
        self.tmux(&["send-keys", "-t", &format!("={name}:"), msg, "Enter"]);
    }
    fn wait_for(&self, args: &[&str], needle: &str) -> String {
        let start = Instant::now();
        loop {
            let s = self.cog(args);
            if s.contains(needle) {
                return s;
            }
            assert!(
                start.elapsed() < Duration::from_secs(5),
                "{args:?} expected {needle:?} in {s:?}"
            );
            sleep(Duration::from_millis(15));
        }
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        for server in ["cogitator-v0", "other"] {
            let _ = self
                .cmd("tmux")
                .args(["-L", server, "kill-server"])
                .output();
        }
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn checked(cmd: &mut Command) -> String {
    let Output {
        status,
        stdout,
        stderr,
    } = cmd.output().unwrap();
    assert!(
        status.success(),
        "{cmd:?} {status}: {}",
        String::from_utf8_lossy(&stderr)
    );
    String::from_utf8(stdout).unwrap()
}

#[test]
fn three_tools_and_exact_stop() {
    let lab = Lab::new();
    checked(lab.cmd("tmux").args([
        "-L",
        "other",
        "-f",
        "/dev/null",
        "new-session",
        "-ds",
        "worker",
        "/bin/sleep",
        "30",
    ]));
    assert!(lab.cog(&["ls"]).contains("No sessions"));
    let dir = "work & play #{session_name}";
    fs::create_dir(lab.0.join(dir)).unwrap();
    for (tool, name) in TOOLS.iter().zip(["worker", "api", "docs"]) {
        lab.cog(&["start", tool, name, dir]);
        let screen = lab.wait_for(&["peek", name], &format!("ready {tool}"));
        assert!(screen.contains(dir), "{screen}");
    }
    let list = lab.cog(&[]);
    for tool in TOOLS {
        assert!(list.contains(tool), "{list}")
    }
    lab.rejects(&["stop", "work"]);
    lab.rejects(&["start", "codex", "worker"]);
    assert!(lab.cog(&["peek", "worker"]).contains("claude"));
    lab.cog(&["stop", "worker"]);
    lab.rejects(&["peek", "worker"]);
    assert!(lab.cog(&["ls"]).contains("docs"));
    checked(
        lab.cmd("tmux")
            .args(["-L", "other", "has-session", "-t", "worker"]),
    );
    lab.send("api", "quit");
    lab.cog(&["stop", "docs"]);
    lab.wait_for(&["ls"], "No sessions");
}

#[test]
fn bad_inputs_cannot_create_sessions() {
    let lab = Lab::new();
    lab.rejects(&["start", "sh", "shell"]);
    lab.rejects(&["start", "codex", "-x"]);
    lab.rejects(&["start", "codex", "demo", "not-a-directory"]);
    fs::remove_file(lab.0.join("opencode")).unwrap();
    assert!(lab
        .rejects(&["start", "opencode", "demo"])
        .contains("missing"));
    assert!(lab.cog(&[]).contains("No sessions"));
}

#[test]
fn attach_interact_detach_and_return() {
    let lab = Lab::new();
    lab.cog(&["start", "codex", "job"]);
    let first = lab.wait_for(&["peek", "job"], "ready codex");
    let pid = first.lines().next().unwrap().split_once("pid=").unwrap().1;
    for turn in ["first", "second"] {
        let mut client = lab
            .cmd("/usr/bin/script")
            .args(["-qefc", "cog attach job", "/dev/null"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        lab.wait_for(&["ls"], "attached");
        let input = client.stdin.as_mut().unwrap();
        write!(input, "{turn}\r").unwrap();
        lab.wait_for(&["peek", "job"], &format!("reply {pid} {turn}"));
        input.write_all(b"\x02d").unwrap();
        lab.wait_for(&["ls"], "detached");
        assert!(client.wait().unwrap().success());
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "release memory benchmark, run explicitly"]
fn memory() {
    assert!(!cfg!(debug_assertions), "run cargo test --release");
    let lab = Lab::new();
    let mut pid = String::new();
    let mut peak = 0;
    let mut baseline = 0;
    for n in 1..=50 {
        let name = format!("job{n}");
        lab.cog(&["start", TOOLS[n % 3], &name]);
        lab.wait_for(&["peek", &name], "ready");
        if n == 1 {
            pid = lab
                .tmux(&["display-message", "-p", "#{pid}"])
                .trim()
                .to_string();
        }
        if matches!(n, 1 | 10 | 50) {
            let rss = sample(&pid, &format!("{n} idle"));
            if n == 1 {
                baseline = rss
            }
            if n == 50 {
                assert!(
                    rss < baseline + 49 * 128,
                    "idle growth exceeds 128 KiB per terminal"
                );
            }
            let out = lab.cmd(COG).args(["ls", "--memory"]).output().unwrap();
            assert!(out.status.success());
            let kb = String::from_utf8(out.stderr)
                .unwrap()
                .split_whitespace()
                .nth(3)
                .unwrap()
                .parse::<usize>()
                .unwrap();
            println!("  cog ls (Rust process) peak {kb} KiB");
            peak = peak.max(kb);
        }
    }
    let mut full = 0;
    for burst in ["burst1", "burst2"] {
        for n in 1..=50 {
            lab.send(&format!("job{n}"), burst)
        }
        for n in 1..=50 {
            lab.wait_for(&["peek", &format!("job{n}")], &format!("done {burst}"));
        }
        let history = lab.tmux(&["list-panes", "-a", "-F", "#{history_size}"]);
        assert_eq!(history.lines().count(), 50);
        for size in history.lines() {
            let size = size.parse::<usize>().unwrap();
            assert!(
                (200..=256).contains(&size),
                "unexpected scrollback length {size}"
            );
        }
        let rss = sample(&pid, burst);
        if full == 0 {
            full = rss
        } else {
            assert!(
                rss <= full + 2048,
                "second burst grew server by more than 2 MiB"
            );
        }
        assert!(rss < 24 * 1024, "50 busy terminals exceed 24 MiB");
    }
    for n in 2..=50 {
        lab.cog(&["stop", &format!("job{n}")]);
    }
    sample(&pid, "1 remaining");
    lab.cog(&["stop", "job1"]);
    lab.wait_for(&["ls"], "No sessions");
    let start = Instant::now();
    while fs::read_to_string(format!("/proc/{pid}/status"))
        .is_ok_and(|status| status.contains("VmRSS:"))
    {
        assert!(
            start.elapsed() < Duration::from_secs(3),
            "host still resident after last stop"
        );
        sleep(Duration::from_millis(20));
    }
    println!("0 remaining: terminal host released");
    assert!(peak < 4 * 1024, "cog ls exceeds 4 MiB");
}

#[cfg(target_os = "linux")]
fn sample(pid: &str, label: &str) -> usize {
    let data = fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).unwrap();
    let kb = |field: &str| {
        data.lines()
            .find(|l| l.starts_with(field))
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
            .parse::<usize>()
            .unwrap()
    };
    let rss = kb("Rss:");
    println!("{label}: tmux server RSS {rss} KiB, PSS {} KiB", kb("Pss:"));
    rss
}
