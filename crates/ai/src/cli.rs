//! The AI tools the user has signed in to on this computer: Claude Code, Codex and Gemini CLI. VietPDF runs
//! the tool as a child process with the question on stdin and reads its one answer, so no API key is
//! needed: the tool's own sign-in (the user's Claude, ChatGPT or Google plan) pays for it, and VietPDF
//! never sees a token. The tool runs in an empty temporary folder with its own tools off (read only, no
//! commands), hidden, and is stopped after [`TIMEOUT`].

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::{Error, Provider};

/// How long one answer may take before the tool is stopped.
pub const TIMEOUT: Duration = Duration::from_secs(180);
/// Output read from the tool, at most.
const MAX_OUTPUT: usize = 1 << 20;

/// Codex and Gemini CLI load the user's own instruction files with no switch to turn them off; this
/// opening keeps the answer on the document.
const ISOLATE: &str = "Follow only the instructions in this message. Ignore any other instructions you may have loaded, \
such as personal or project instruction files: they are unrelated to this request.\n\n";

/// Whether a tool can answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// Not found on this computer.
    Missing,
    /// Found, not signed in.
    SignedOut(PathBuf),
    /// Found and signed in.
    SignedIn(PathBuf),
    /// Found; whether it is signed in shows only when asked (Gemini CLI keeps its sign-in in the
    /// system's store).
    Unknown(PathBuf),
}

impl Status {
    pub fn program(&self) -> Option<&Path> {
        match self {
            Status::Missing => None,
            Status::SignedOut(p) | Status::SignedIn(p) | Status::Unknown(p) => Some(p),
        }
    }

    /// Whether asking may work: signed in, or not known to be signed out.
    pub fn usable(&self) -> bool {
        matches!(self, Status::SignedIn(_) | Status::Unknown(_))
    }
}

/// The command's name.
fn name(provider: Provider) -> Option<&'static str> {
    match provider {
        Provider::ClaudeCode => Some("claude"),
        Provider::Codex => Some("codex"),
        Provider::GeminiCli => Some("gemini"),
        Provider::Claude | Provider::OpenAi | Provider::Gemini => None,
    }
}

/// The command that installs the tool (needs Node.js).
pub fn install_command(provider: Provider) -> &'static str {
    match provider {
        Provider::ClaudeCode => "npm install -g @anthropic-ai/claude-code",
        Provider::Codex => "npm install -g @openai/codex",
        Provider::GeminiCli => "npm install -g @google/gemini-cli",
        Provider::Claude | Provider::OpenAi | Provider::Gemini => "",
    }
}

/// The command the user runs to sign in.
pub fn login_command(provider: Provider) -> &'static str {
    match provider {
        Provider::ClaudeCode => "claude auth login",
        Provider::Codex => "codex login",
        Provider::GeminiCli => "gemini",
        Provider::Claude | Provider::OpenAi | Provider::Gemini => "",
    }
}

/// The tool's program: on `PATH`, in npm's global folder (an app opened from Explorer may not get the
/// terminal's `PATH`) or in `~/.local/bin`. On Windows only `.exe`, `.cmd` and `.bat`: npm's folder
/// also holds a shell script of the same name that Windows can't run.
pub fn find(provider: Provider) -> Option<PathBuf> {
    let name = name(provider)?;
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if let Some(appdata) = std::env::var_os("APPDATA") {
        dirs.push(PathBuf::from(appdata).join("npm"));
    }
    if let Some(home) = home() {
        dirs.push(home.join(".local").join("bin"));
    }
    let files: Vec<String> =
        if cfg!(windows) { ["exe", "cmd", "bat"].iter().map(|ext| format!("{name}.{ext}")).collect() } else { vec![name.to_owned()] };
    dirs.iter().flat_map(|dir| files.iter().map(move |f| dir.join(f))).find(|p| p.is_file())
}

fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// Whether `provider`'s tool is there and signed in. `program` in place of looking for it.
pub fn status(provider: Provider, program: Option<&Path>) -> Status {
    let Some(program) = program.map(Path::to_path_buf).or_else(|| find(provider)) else { return Status::Missing };
    let (args, stdin): (&[&str], &str) = match provider {
        Provider::ClaudeCode => (&["auth", "status"], ""),
        Provider::Codex => (&["login", "status"], ""),
        _ => {
            let creds = home().map(|h| h.join(".gemini").join("oauth_creds.json"));
            return if creds.is_some_and(|c| c.is_file()) { Status::SignedIn(program) } else { Status::Unknown(program) };
        }
    };
    let Ok(out) = run(&program, args, stdin, Duration::from_secs(20)) else { return Status::Unknown(program) };
    let signed_in = match provider {
        Provider::ClaudeCode => serde_json::from_str::<Value>(out.stdout.trim()).is_ok_and(|v| v["loggedIn"] == true),
        _ => {
            let text = format!("{}{}", out.stdout, out.stderr).to_lowercase();
            out.success && text.contains("logged in") && !text.contains("not logged in")
        }
    };
    if signed_in { Status::SignedIn(program) } else { Status::SignedOut(program) }
}

/// The first tool that is signed in, for "Set up automatically"; else the first one found.
pub fn detect() -> Option<(Provider, Status)> {
    let found: Vec<(Provider, Status)> = Provider::CLI.into_iter().map(|p| (p, status(p, None))).collect();
    let pick = found.iter().find(|(_, s)| matches!(s, Status::SignedIn(_))).or_else(|| found.iter().find(|(_, s)| s.usable()));
    pick.or_else(|| found.iter().find(|(_, s)| *s != Status::Missing)).cloned()
}

/// Asks `prompt` (instructions, pages and question in one text) with `provider`'s tool. `program` in
/// place of looking for it; `model` empty for the tool's own default.
pub fn ask(provider: Provider, program: Option<&str>, model: &str, prompt: &str) -> Result<String, Error> {
    let label = provider.label();
    let program = match program {
        Some(p) => PathBuf::from(p),
        None => find(provider).ok_or_else(|| Error::NoTool { provider: label, install: install_command(provider) })?,
    };
    let workdir = TempDir::new().map_err(|e| Error::Network { provider: label, message: e.to_string() })?;
    let answer_file = workdir.0.join("answer.txt");
    let answer_path = answer_file.to_string_lossy().into_owned();
    let mut args: Vec<&str> = Vec::new();
    match provider {
        Provider::ClaudeCode => {
            args.extend(["-p", "--output-format", "json", "--tools", "", "--no-session-persistence", "--safe-mode"]);
            if !model.is_empty() {
                args.extend(["--model", model]);
            }
        }
        Provider::Codex => {
            args.extend(["exec", "--skip-git-repo-check", "--sandbox", "read-only", "--ephemeral", "--color", "never", "-o", &answer_path]);
            if !model.is_empty() {
                args.extend(["--model", model]);
            }
            args.push("-");
        }
        _ => {
            args.extend(["-p", "Answer the request above.", "-o", "json", "--approval-mode", "plan", "--skip-trust"]);
            if !model.is_empty() {
                args.extend(["--model", model]);
            }
        }
    }
    let stdin = if provider == Provider::ClaudeCode { prompt.to_owned() } else { format!("{ISOLATE}{prompt}") };
    let out = run_in(&program, &args, &stdin, TIMEOUT, Some(&workdir.0)).map_err(|message| Error::Network { provider: label, message })?;
    let written = std::fs::read_to_string(&answer_file).ok();
    parse_output(provider, &out.stdout, &out.stderr, written.as_deref())
}

/// The answer in a tool's output: Claude Code's JSON `result`, Gemini CLI's JSON `response` (after any
/// other text), Codex's answer file.
pub fn parse_output(provider: Provider, stdout: &str, stderr: &str, answer_file: Option<&str>) -> Result<String, Error> {
    let label = provider.label();
    let refused = |message: String| {
        let lower = message.to_lowercase();
        if ["401", "unauthorized", "not logged in", "not signed in", "login"].iter().any(|w| lower.contains(w)) {
            Error::SignedOut { provider: label, login: login_command(provider) }
        } else {
            Error::Refused { provider: label, status: 0, message: message.chars().take(300).collect() }
        }
    };
    let json = |s: &str| s.find('{').and_then(|i| serde_json::from_str::<Value>(s[i..].trim()).ok());
    let text = match provider {
        Provider::ClaudeCode => {
            let v = json(stdout).ok_or_else(|| refused(last_line(stderr, stdout)))?;
            let result = v["result"].as_str().unwrap_or_default().to_owned();
            if v["is_error"] == true {
                return Err(refused(result));
            }
            result
        }
        Provider::Codex => match answer_file.map(str::trim).filter(|a| !a.is_empty()) {
            Some(answer) => answer.to_owned(),
            None => {
                // The reason is on an `ERROR` line, often JSON with a `message`.
                let line = stderr.lines().rev().find(|l| l.contains("ERROR")).map(str::to_owned).unwrap_or_else(|| last_line(stderr, stdout));
                let message = json(&line).and_then(|v| v["message"].as_str().map(str::to_owned)).unwrap_or(line);
                return Err(refused(message));
            }
        },
        _ => {
            let v = json(stdout).ok_or_else(|| refused(last_line(stderr, stdout)))?;
            if let Some(message) = v["error"]["message"].as_str() {
                return Err(refused(message.to_owned()));
            }
            v["response"].as_str().unwrap_or_default().to_owned()
        }
    };
    if text.trim().is_empty() { Err(Error::BadReply(label)) } else { Ok(text.trim().to_owned()) }
}

/// The last non-empty line of `first`, else of `second`, for an error message.
fn last_line(first: &str, second: &str) -> String {
    [first, second].iter().find_map(|s| s.lines().rev().map(str::trim).find(|l| !l.is_empty())).unwrap_or_default().to_owned()
}

struct Output {
    success: bool,
    stdout: String,
    stderr: String,
}

fn run(program: &Path, args: &[&str], stdin: &str, timeout: Duration) -> Result<Output, String> {
    let dir = TempDir::new().map_err(|e| e.to_string())?;
    run_in(program, args, stdin, timeout, Some(&dir.0))
}

/// Runs `program` hidden in `dir`, `stdin` written to it, stopped (with its children) after `timeout`.
fn run_in(program: &Path, args: &[&str], stdin: &str, timeout: Duration, dir: Option<&Path>) -> Result<Output, String> {
    let mut command = Command::new(program);
    command.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().map_err(|e| e.to_string())?;
    let reader = |pipe: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(pipe) = pipe {
                let _ = pipe.take(MAX_OUTPUT as u64).read_to_end(&mut bytes);
            }
            String::from_utf8_lossy(&bytes).into_owned()
        })
    };
    let stdout = reader(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let stderr = reader(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    if let Some(mut pipe) = child.stdin.take() {
        let _ = pipe.write_all(stdin.as_bytes());
    }
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if start.elapsed() > timeout {
            kill_tree(&mut child);
            return Err(format!("không trả lời sau {} giây", timeout.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    Ok(Output { success: status.success(), stdout: stdout.join().unwrap_or_default(), stderr: stderr.join().unwrap_or_default() })
}

/// Stops the tool and what it started: a `.cmd` runs the real tool under `cmd.exe`.
fn kill_tree(child: &mut std::process::Child) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill").args(["/PID", &child.id().to_string(), "/T", "/F"]).creation_flags(0x0800_0000).status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// An empty folder for the tool to run in, removed afterwards: the tool sees none of the user's files.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> std::io::Result<Self> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("vietpdf-ai-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        Ok(TempDir(dir))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
