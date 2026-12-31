//! phfake: the fake programs that stand in for agents, editors and probes in
//! ph's panes during the workflows and the battery. One small standalone
//! executable that runs as a real process on a real pty.
//!
//!   phfake sh       a line shell: echoes typing, prompt with the OSC 133;A mark.
//!                   Lines: echo X, flood N, edit, agent --session-id S, cd DIR, env NAME,
//!                   exit N (exit with code N), selfkill N (kill itself with signal N).
//!                   A line that starts with claude or codex is run by /bin/sh, as
//!                   the owner's shell would, and then it is a line shell again.
//!                   So is one that ends in "; exit", and with that it ends.
//!   phfake agent    reports OSC 7501 states on cue lines: work, ask, y, finish,
//!                   fail, quit, die, rename NAME, and as Claude Code with work behind it:
//!                   task N [N...] is a turn that ends with N things still running,
//!                   then one that it starts by itself 3 s later (gap=MS) for each further N.
//!                   The hooks of ph setup run in it, and the report stays `working`
//!                   until nothing is left. bg-ask asks for something behind it.
//!                   report K=V,K=V... prints any OSC 7501 record, msg and title in
//!                   plain words; asks ID COMMAND runs the hook of a subagent's permission,
//!                   prompts TEXT that of a prompt that no record tells of, and
//!                   permit [ID] TOOL {JSON} asks for a permission with the hook that waits
//!                   for the answer, and prints what that says. With a file "asks-next" in PH_DIR it asks something else in the same moment.
//!                   needs REASON is `ph needs`, run from inside the agent.
//!                   --session-id S / --resume S. Started as claude
//!                   or codex with a prompt, it shows it (quoted), keeps it in a
//!                   transcript in its store, and works on it. id=S in
//!                   the prompt is its session id. A prompt can follow what resumes
//!                   a session too, and --model ID or --name NAME is left out. What ph adds to its system
//!                   prompt goes to $PH_DIR/told-PANE, and its arguments with | between them to told-args-PANE. After --session-id only words with a space are a prompt:
//!                   a single word is just there to be seen (n04). As claude it refuses to resume
//!                   a session without a transcript, as the real one does. One is
//!                   there from the start, as if something had been said, but for
//!                   an id that starts with "unsaid": that waits for a first line.
//!                   One that starts with "lost" cannot be resumed as claude all the same.
//!                   Resumed with an id that starts with "blip" it says `working` for a moment, and then `idle`.
//!                   Resumed as claude with an id that starts with "dialog", it asks first whether
//!                   to resume, and says no state until a line is entered.
//!                   As copilot it refuses the same (--resume=S, --session-id=S),
//!                   and an id whose folder is there without a word in it;
//!                   with the id "unseen" it leaves no files at all, like one
//!                   that has only just started.
//!                   A line that begins with "From ", as ph tell sends it, begins a turn, or
//!                   waits for the end of the one that goes on: "took N lines: FIRST | LAST".
//!                   With a file "helper" in PH_DIR an agent runs a program of its own name beside
//!                   it, in its own job, for as many ms as the file says, and only then reports.
//!                   With --paste it asks for bracketed paste, and a paste is one line. C-c and C-u
//!                   empty its line then, C-w takes out a word, and C-x takes the key after it for a command.
//!                   With a file "late" in PH_DIR it says so many ms after such a line that it works.
//!                   With a file "asks-at-paste" in PH_DIR it asks something right after the next paste, once.
//!                   dialog FILE shows that file as a dialog of Claude Code's, and again when it changes, says that it asks something (not
//!                   for one with "Run anyway?", which stands there after a turn), and prints the keys that answered it.
//!                   /permissions, with a file "recent" in PH_DIR, shows Claude Code's list of recently blocked actions from it (JSON, a list of
//!                   [title, call]): Up and Down, r and Escape do there what they do in the real one, and it says what was let go and
//!                   goes on. With a file "stays" in PH_DIR it does not go on, and a dialog does not hear its keys.
//!                   While there is a file "deaf" in PH_DIR it reads nothing that is typed, until there is a file "hears" too.
//!                   With a file "hangs" it stands still, as by a SIGSTOP, as soon as that list is drawn, and takes that file away just before.
//!                   With a file "again" a dialog takes its keys once, renames that to "ran-once" and asks the same again.
//!                   Its command stands in an input box until Enter. With a file "asks-at" in PH_DIR, which holds "typed" or a key, it shows a
//!                   question of its own once the command is typed, or in place of what that key does there, once, and reports no state for it.
//!                   box TEXT draws the input box of Claude Code with that in it. Copilot's looks the same,
//!                   but in a window like Ghostty's: heavy TEXT.
//!                   trust asks whether the folder is trusted, as Copilot does: in a frame, with no line to type in, and still `idle`;
//!                   trust help has a row below the frame.
//!   phfake play TAPE  plays what a real agent once did (tests/recorded): it draws the same, and goes on only when ph has sent the very bytes
//!                   that the real one got then. What comes otherwise it says, and in the file "tape-notes" in PH_DIR.
//!   phfake keys     asks for kitty keyboard flag 1 and bracketed paste, prints input.
//!   phfake keylog   like keys, prints everything received so far as all=...
//!   phfake mouse    asks for SGR mouse reports and focus events, prints input.
//!   phfake pictures sends pictures by the kitty graphics protocol. Lines:
//!                   send ID DATA MORE [KEYS]: a picture of one pixel in two pieces;
//!                   show ID COLS ROWS: the characters that stand for it, then "shown ID";
//!                   put ID KEYS DATA: any other command, with a=q or a=d and the like;
//!                   flood ID N: N pictures of a megabyte, from that number on;
//!                   say ID TEXT/TEXT: what its rows say; clear. Prints each answer
//!                   as got "...".
//!   phfake query    sends DA1 on start and prints the replies.
//!   phfake hupless  ignores SIGHUP and SIGTERM and never exits on its own.
//!   phfake colours  asks for the background, foreground and cursor colours,
//!                   palette colour 1 and the cell size, then a second later
//!                   prints each answer and how many answers came for each.
//!   phfake editor   Neovim with two splits side by side and vim-tmux-navigator's
//!                   logic: C-h/C-l move between its splits, and at its edge (or
//!                   for C-j/C-k) it runs `$PH_BIN move <dir>`. Prints split=...
//!   phfake soak N     an agent that fills its history, then goes through as many changes of a state, each with a burst of rows,
//!                     as each line that it reads says (seed N).
//!   phfake hostile N  writes hostile output (seed N), then a reset and a known screen.
//!   phfake scribble N  for each line typed, a few hundred small random changes
//!                   to the screen a few at a time (seed N), then "scribbled" and
//!                   the line. What it leaves is any screen, not a known one.
//!   phfake tui N    for each line typed, 60 repaints as Claude Code does them
//!                   (seed N): held frames, a table, a growing list of agents, a
//!                   spinner, a status line of emoji, scrolls, reports with emoji
//!                   in the message. Then "painted" and the line.
//!   phfake ghostty PROGRAM [ARG...]
//!                   a terminal round a program: a pty of its own, what is typed and
//!                   printed passed on, and Ghostty's name when it is asked. Each
//!                   SIGUSR2 adds a line to the file "reloads", as Ghostty reads its
//!                   config again.
//!   phfake as PANE COMMAND [ARG...]
//!                   not for a pane: the fake program in PANE runs COMMAND as a child of its own, in this folder and
//!                   without input, as an agent does with a tool call. Here comes what it printed and how it ended.
//!                   ph takes a command for the pane that it runs in, whatever it says, so a workflow
//!                   speaks as an agent in this way.
//!   phfake loginwindow PID...
//!                   not for a pane: sends each SIGTERM, as macOS does to all that was started from an app when that ends.
//!                   ph takes it for loginwindow where PH_LOGINWINDOW is the path of this program.
//!   phfake floor    with a file `letters` a Floor that takes these after C-a (floor_keys). Else it
//!                   stands for the program of the Phactory Floor: says to ph that it can answer, unless a file `mute`
//!                   is there, and then answers the first question of $PH_ASKS from its own process: yes,
//!                   enter PANE CARD yes|no TEXT, the answer on a card for that session (enter@ID@SESSION: with that id, for that session), title TEXT, what the cards after it are called, enter-ready, send@ID TEXT, an answer for the
//!                   phantom and what $PH_ANSWERS says of it right after, run@ID TEXT, the same by ph floor --id, no WHY, late (yes, to the card as it stands now, but only once a file "late-goes" is in PH_DIR), wrong (yes, to a changed text), child (yes, by a program it
//!                   starts). It prints what ph says.
//!   phfake transcript claude|codex ID FOLDER HOW AGE PROMPT...
//!                   not for a pane: adds prompts to a session in the store of
//!                   that agent (./claude, ./codex, or $STORE), as it would keep
//!                   them. HOW is what started it (cli, sdk-cli, exec); AGE is
//!                   how long ago, as 5m, 2h or 3d. FOLDER is made if needed.
//!
//! Every program sets its title to size=WxH so a test sees the size it was given.
use ph_tools::{Rng, atoi, b64_decode, b64_encode, lossy, mkdir_all, quote, write_file};
use std::fs::File;
use std::io::{Read, Write};
use std::mem::ManuallyDrop;
use std::os::fd::FromRawFd;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// What `phfake pictures` prints for a line.
fn picture(line: &str) -> String {
    let w: Vec<&str> = line.split_whitespace().collect();
    let arg = |i: usize| w.get(i).copied().unwrap_or("");
    let id = atoi(arg(1));
    match arg(0) {
        "send" => {
            let keys = if arg(4).is_empty() { "a=T,U=1" } else { arg(4) };
            format!("\x1b_Gi={id},{keys},f=32,s=1,v=1,m=1;{}\x1b\\\x1b_Gm=0;{}\x1b\\", arg(2), arg(3))
        }
        "put" => format!("\x1b_Gi={id},{};{}\x1b\\", arg(2), arg(3)),
        "say" => format!("\x1b_ph;{id};{}\x1b\\", ph_tools::b64_encode(w[2..].join(" ").replace('/', "\n").as_bytes())),
        "show" => {
            // The marks of rows and columns 0 to 7. Only the first cell of a row has its own.
            const MARKS: [char; 8] = ['\u{305}', '\u{30d}', '\u{30e}', '\u{310}', '\u{312}', '\u{33d}', '\u{33e}', '\u{33f}'];
            let row = |r: &char| format!("\x1b[38;2;{};{};{}m\u{10eeee}{r}\u{305}{}\x1b[0m\r\n", id >> 16 & 255, id >> 8 & 255, id & 255, "\u{10eeee}".repeat(atoi(arg(2)) as usize - 1));
            MARKS.iter().take(atoi(arg(3)) as usize).map(row).collect::<String>() + &format!("shown {id}\r\n")
        }
        "flood" => {
            let part = "A".repeat(4000);
            let one = |n: i64| (0..250).map(|i| format!("\x1b_G{}m={};{part}\x1b\\", if i == 0 { format!("i={},a=T,U=1,f=32,s=1,v=1,q=2,", id + n) } else { String::new() }, (i < 249) as u8)).collect::<String>();
            (0..atoi(arg(2))).map(one).collect::<String>() + &format!("flooded {}\r\n", arg(2))
        }
        "clear" => "\x1b[H\x1b[2J".into(),
        _ => String::new(),
    }
}

fn size() -> (u16, u16) {
    // SAFETY: winsize is plain data and TIOCGWINSZ fills it.
    unsafe {
        let mut ws: libc::winsize = std::mem::zeroed();
        libc::ioctl(0, libc::TIOCGWINSZ, &mut ws);
        (ws.ws_col, ws.ws_row)
    }
}

fn raw_mode() {
    // SAFETY: termios is plain data, filled by tcgetattr before it is used.
    unsafe {
        let mut t: libc::termios = std::mem::zeroed();
        libc::tcgetattr(0, &mut t);
        t.c_lflag &= !(libc::ECHO | libc::ICANON | libc::ISIG | libc::IEXTEN);
        t.c_iflag &= !(libc::ICRNL | libc::IXON);
        t.c_oflag &= !libc::OPOST;
        libc::tcsetattr(0, libc::TCSANOW, &t);
    }
}

/// Write to the terminal unbuffered, one write per call, ignoring errors: the
/// terminal may be gone. (std's stdout would split a burst at its last newline.)
fn out(b: impl AsRef<[u8]>) {
    // SAFETY: fd 1 stays open for the life of the process, and is not closed here.
    let f = ManuallyDrop::new(unsafe { File::from_raw_fd(1) });
    let _ = (&*f).write_all(b.as_ref());
}

/// Held while a repaint is half written, so that the title of a new size, which
/// another thread writes, does not land inside an escape sequence. A real
/// program has one thread that writes.
static HALF: Mutex<()> = Mutex::new(());

fn sleep_ms(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// The name this program was started under (phfake, claude, codex, nvim).
fn my_name() -> String {
    let a0 = std::env::args_os().next().unwrap_or_default();
    a0.to_string_lossy().rsplit('/').next().unwrap_or("").to_string()
}

#[derive(Default)]
struct FakeProg {
    kind: String,
    all: Arc<Mutex<Vec<u8>>>,
    session: String,
    line: Vec<u8>,
    agent: bool,
    /// --paste: it knows bracketed paste, what has come of an escape sequence, and whether it is in one.
    pastes: bool,
    held: Vec<u8>,
    pasting: bool,
    /// C-x came, and the next key names a command.
    chord: bool,
    /// The keys pressed in the dialog that is shown.
    dialog: Option<Vec<u8>>,
    /// The list of blocked actions that is shown: the marked row, and what r was pressed on.
    blocked: Option<(usize, Vec<String>, usize)>,
    /// It works, and what was sent to it meanwhile.
    busy: bool,
    queue: Vec<String>,
    cols: u16,
    rows: u16,
    exit_code: i32,
    sig: i32,
    resumed: bool,
    prompt: String,
}

/// Local time in strftime's format.
fn now(format: &std::ffi::CStr) -> String {
    let mut buf = [0u8; 64];
    // SAFETY: tm is plain data, and strftime writes at most the given size.
    let n = unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        libc::strftime(buf.as_mut_ptr().cast(), buf.len(), format.as_ptr(), &tm)
    };
    lossy(&buf[..n])
}

/// Leave the file an agent keeps for its session, as the real one does:
/// Claude Code's <config>/sessions/<pid>.json, or the first line of a Codex
/// rollout file named after the session id.
fn write_session(id: &str, prompt: &str) {
    let pid = std::process::id();
    let cwd = std::env::current_dir().unwrap_or_default().to_string_lossy().into_owned();
    let mut id = if id.is_empty() { format!("fake-{pid}") } else { id.to_string() };
    let dir_of = |var| std::env::var(var).ok().filter(|d| !d.is_empty());
    match my_name().as_str() {
        "claude" | "claude.exe" => {
            let Some(dir) = dir_of("CLAUDE_CONFIG_DIR") else { return };
            mkdir_all(&format!("{dir}/sessions"), 0o700);
            let s = format!(r#"{{"pid":{pid},"sessionId":{},"cwd":{}}}"#, quote(id.as_bytes()), quote(cwd.as_bytes()));
            let _ = write_file(&format!("{dir}/sessions/{pid}.json"), s.as_bytes(), 0o600);
            if !prompt.is_empty() {
                transcript(&["claude", &id, &cwd, "cli", "0m", prompt].map(String::from), &dir);
            } else if !id.starts_with("unsaid") && !has_transcript(&dir, &id) {
                transcript(&["claude", &id, &cwd, "cli", "0m"].map(String::from), &dir);
            }
        }
        "codex" => {
            let Some(dir) = dir_of("CODEX_HOME") else { return };
            // It names no session before the first prompt.
            if prompt.is_empty() && id.starts_with("unsaid") {
                return;
            }
            id.push_str(&"0".repeat(36usize.saturating_sub(id.len()))); // Codex ids are 36-character UUIDs
            let day = format!("{dir}/sessions/{}", now(c"%Y/%m/%d"));
            mkdir_all(&day, 0o700);
            let mut s = format!("{{\"type\":\"session_meta\",\"payload\":{{\"id\":{},\"cwd\":{}}}}}\n", quote(id.as_bytes()), quote(cwd.as_bytes()));
            if !prompt.is_empty() {
                s += &(codex_prompt("2026-01-02T03:04:05.000Z", prompt) + "\n");
            }
            let path = format!("{day}/rollout-{}-{id}.jsonl", now(c"%Y-%m-%dT%H-%M-%S"));
            let _ = write_file(&path, s.as_bytes(), 0o600);
            // It stays open for as long as the session does, as in a Codex without a server. An id that begins with
            // "served" is of one whose sessions are open in a server of its own and not in it, as the real 0.180.0 has it.
            if !id.starts_with("served") {
                std::mem::forget(std::fs::OpenOptions::new().append(true).open(&path));
            }
        }
        "copilot" => {
            let Some(dir) = dir_of("COPILOT_HOME").filter(|_| id != "unseen") else { return };
            let own = format!("{dir}/session-state/{id}");
            mkdir_all(&own, 0o700);
            let _ = write_file(&format!("{own}/inuse.{pid}.lock"), b"", 0o600);
            let said = format!(r#"{{"type":"user.message","data":{{"content":{}}}}}"#, quote(prompt.as_bytes()));
            if !prompt.is_empty() || !id.starts_with("unsaid") {
                let _ = write_file(&format!("{own}/events.jsonl"), said.as_bytes(), 0o600);
            }
        }
        _ => {}
    }
}

/// What /rename leaves, as seen with the real ones: Claude Code changes the file
/// of the running session, Codex adds a line to its index, and Copilot writes the
/// session's workspace.yaml.
fn write_name(id: &str, name: &str) {
    let dir = |var| std::env::var(var).unwrap_or_default();
    let pid = std::process::id();
    match my_name().as_str() {
        "codex" => {
            let line = format!(r#"{{"id":"{id:0<36}","thread_name":{}}}"#, quote(name.as_bytes()));
            let f = std::fs::OpenOptions::new().create(true).append(true).open(format!("{}/session_index.jsonl", dir("CODEX_HOME")));
            let _ = f.and_then(|mut f| writeln!(f, "{line}"));
        }
        "copilot" => {
            let id = if id.is_empty() { format!("fake-{pid}") } else { id.into() };
            let _ = write_file(&format!("{}/session-state/{id}/workspace.yaml", dir("COPILOT_HOME")), format!("id: {id}\nname: {name}\nuser_named: true\n").as_bytes(), 0o600);
        }
        _ => {
            let s = format!(r#"{{"pid":{pid},"sessionId":{},"name":{},"nameSource":"user"}}"#, quote(id.as_bytes()), quote(name.as_bytes()));
            let _ = write_file(&format!("{}/sessions/{pid}.json", dir("CLAUDE_CONFIG_DIR")), s.as_bytes(), 0o600);
        }
    }
}

fn has_transcript(store: &str, id: &str) -> bool {
    std::fs::read_dir(format!("{store}/projects")).into_iter().flatten().flatten().any(|d| d.path().join(format!("{id}.jsonl")).exists())
}

fn codex_prompt(time: &str, prompt: &str) -> String {
    format!(r#"{{"timestamp":"{time}","type":"response_item","payload":{{"type":"message","role":"user","content":[{{"type":"input_text","text":{}}}]}}}}"#, quote(prompt.as_bytes()))
}

/// A session as its agent keeps it in `store`: see `transcript` at the top.
fn transcript(a: &[String], store: &str) {
    let [agent, id, folder, how, age, prompts @ ..] = a else { panic!("phfake transcript claude|codex ID FOLDER HOW AGE PROMPT...") };
    let unit = match age.chars().last() {
        Some('m') => 60,
        Some('h') => 3600,
        _ => 86400,
    };
    let mut buf = [0u8; 64];
    // SAFETY: gmtime_r fills a tm we own, strftime writes at most buf.len() bytes.
    let n = unsafe {
        let at = libc::time(std::ptr::null_mut()) - atoi(age.trim_end_matches(char::is_alphabetic)) * unit;
        let mut tm: libc::tm = std::mem::zeroed();
        libc::gmtime_r(&at, &mut tm);
        libc::strftime(buf.as_mut_ptr().cast(), buf.len(), c"%Y-%m-%dT%H:%M:%S.000Z".as_ptr(), &tm)
    };
    let time = lossy(&buf[..n]);
    mkdir_all(folder, 0o700);
    let cwd = std::fs::canonicalize(folder).expect("the folder").to_string_lossy().into_owned();
    let q = |s: &str| quote(s.as_bytes());
    let (path, mut text) = if agent == "claude" {
        (format!("{store}/projects/{}/{id}.jsonl", cwd.replace(|c: char| !c.is_ascii_alphanumeric(), "-")), String::new())
    } else {
        let meta = format!(r#"{{"timestamp":"{time}","type":"session_meta","payload":{{"id":{},"cwd":{},"source":{}}}}}"#, q(id), q(&cwd), q(how));
        (format!("{store}/sessions/2026/01/02/rollout-2026-01-02T03-04-05-{id}.jsonl"), meta + "\n")
    };
    for p in prompts {
        text += &if agent == "claude" {
            format!(r#"{{"isSidechain":false,"message":{{"role":"user","content":{}}},"type":"user","timestamp":"{time}","cwd":{},"entrypoint":{}}}"#, q(p), q(&cwd), q(how))
        } else {
            codex_prompt(&time, p)
        };
        text.push('\n');
    }
    mkdir_all(path.rsplit_once('/').expect("a folder").0, 0o700);
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path).expect("the transcript");
    f.write_all(text.as_bytes()).expect("written");
}


fn osc7501(state: &str, kind: &str) -> String {
    let kind = if kind.is_empty() { String::new() } else { format!(":kind={kind}") };
    format!("\x1b]7501;state={state}{kind}\x1b\\")
}

/// Turns of Claude Code, one for each number: how many things still run when it
/// ends. What it reports and when the hooks run was measured with 2.1.353
/// (research/spikes/agent-state in the design record) and is documented.
fn turns(ends: &[i64], gap: i64) {
    let (began, mut ahead) = (std::time::Instant::now(), 0);
    for (i, n) in ends.iter().enumerate() {
        if i > 0 {
            // The gap goes by on the daemon's clock, among its own timers: what was written
            // above gets there first. Each turn begins at its time however long the hooks of
            // the last one took, but never before ph has taken its end for one (2 s).
            sleep_ms(100);
            let left = (i as i64 * (gap + 300) - ahead - began.elapsed().as_millis() as i64).max(2100);
            ahead += left;
            // Asked right here: a program for it took two seconds to start on a busy machine.
            let ask = format!(r#"{{"op":"advance","a":{left}}}"#);
            if let Ok(mut s) = std::os::unix::net::UnixStream::connect(std::env::var("PH_SOCK").unwrap_or_default()) {
                let _ = s.write_all(&[b"J", &(ask.len() as u32).to_be_bytes()[..], ask.as_bytes()].concat());
                let _ = std::io::Read::read_to_end(&mut s, &mut Vec::new());
            }
        }
        out(osc7501("working", "") + "working...\r\n");
        hook(r#"{"hook_event_name":"UserPromptSubmit","prompt":"x"}"#);
        sleep_ms(300);
        let tasks = vec![r#"{"id":"t","type":"subagent","status":"running","description":"x"}"#; *n as usize].join(",");
        hook(&format!(r#"{{"hook_event_name":"Stop","stop_hook_active":false,"last_assistant_message":"ok","background_tasks":[{tasks}],"session_crons":[]}}"#));
        // "still running"
        out(if *n > 0 { "\x1b]7501;state=working:msg=c3RpbGwgcnVubmluZw==\x1b\\".into() } else { osc7501("done", "") } + "turn over\r\n> ");
    }
}

/// Run ph's hook as Claude Code does, with the event on stdin.
fn hook(event: &str) {
    let child = Command::new("/bin/sh").args(["-c", "[ -z \"$PH_PANE\" ] || \"$PH_BIN\" hook || true"]).env("CLAUDE_CODE_ENTRYPOINT", "cli").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    let Ok(mut child) = child else { return };
    let _ = child.stdin.take().map(|mut i| i.write_all(event.as_bytes()));
    let _ = child.wait();
}

/// That hook for a question of which only the row is looked at: nobody waits for what it says.
fn ask_hook(event: &str) {
    let event = event.to_string();
    std::thread::spawn(move || permit(&event, ""));
}

/// The hook that Claude Code waits for: what it printed, and then what comes of it.
fn permit(event: &str, about: &str) -> String {
    let child = Command::new("/bin/sh").args(["-c", "[ -z \"$PH_PANE\" ] || \"$PH_BIN\" hook --hold || true"]).env("CLAUDE_CODE_ENTRYPOINT", "cli").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
    let Ok(mut child) = child else { return "no hook\r\n".into() };
    let _ = child.stdin.take().map(|mut i| i.write_all(event.as_bytes()));
    let said = child.wait_with_output().map(|o| lossy(&o.stdout)).unwrap_or_default();
    if said.trim().is_empty() {
        return format!("no word from it: {about}\r\n");
    }
    let next = if in_dir("asks-next") { osc7501("blocked", "permission:msg=ZWRpdCBtYWluLmdv") } else { String::new() };
    osc7501("working", "") + &format!("hook: {}\r\n", said.trim()) + &next
}

const PROMPT: &str = "\x1b]133;A\x07$ ";

impl FakeProg {
    fn title(&self) -> String {
        format!("\x1b]2;size={}x{}\x07", self.cols, self.rows)
    }

    fn start(&mut self, argv: &[String]) -> String {
        let out = self.title();
        match self.kind.as_str() {
            "agent" => {
                self.agent = true;
                let ms = std::fs::read_to_string(format!("{}/helper", std::env::var("PH_DIR").unwrap_or_default())).unwrap_or_default();
                if !ms.is_empty() {
                    let quiet = std::process::Stdio::null;
                    let helper = Command::new(std::env::current_exe().expect("own path")).args(["helper", ms.trim()]).stdin(quiet()).stdout(quiet()).spawn();
                    std::thread::spawn(move || helper.map(|mut h| h.wait()));
                }
                // a resumed Codex appends to its old rollout
                if !(self.resumed && my_name() == "codex") {
                    write_session(&self.session, &self.prompt);
                }
                let hello = if argv.join(" ").contains("--resume") || self.resumed {
                    format!("resumed {}\r\n", self.session)
                } else {
                    format!("agent {} ready\r\n", self.session)
                };
                if !self.prompt.is_empty() {
                    return out + &hello + &osc7501("working", "") + &format!("prompt {}\r\n> ", quote(self.prompt.as_bytes()));
                }
                self.pastes = argv.iter().any(|a| a == "--paste");
                // As the real one did at a restart on 28 December 2026: `working`, and `idle` in the same second.
                let blip = if hello.starts_with("resumed blip") { osc7501("working", "") } else { String::new() };
                out + &hello + if self.pastes { "\x1b[?2004h" } else { "" } + &blip + &osc7501("idle", "") + "> "
            }
            "keys" | "keylog" => out + "\x1b[>1u\x1b[?2004hkeys ready\r\n",
            "mouse" => out + "\x1b[?1000h\x1b[?1006h\x1b[?1004hmouse ready\r\n",
            "pictures" => out + "pictures ready\r\n",
            "query" => out + "query\r\n\x1b[c",
            "hupless" => out + "hupless ready\r\n",
            "editor" => out + "editor ready split=left\r\n",
            "colours" => out + "colours\r\n\x1b]11;?\x1b\\\x1b]10;?\x1b\\\x1b]12;?\x1b\\\x1b]4;1;?\x1b\\\x1b[16t",
            _ => out + PROMPT,
        }
    }

    /// Returns output and whether the program exits.
    fn input(&mut self, b: &[u8]) -> (Vec<u8>, bool) {
        match self.kind.as_str() {
            "keylog" => {
                let mut all = self.all.lock().unwrap();
                all.extend_from_slice(b);
                return (format!("all={}\r\n", quote(&all).trim_matches('"')).into(), false);
            }
            "editor" => return (self.editor_keys(b).into(), false),
            "colours" => {
                self.all.lock().unwrap().extend_from_slice(b);
                return (Vec::new(), false);
            }
            "pictures" if b.starts_with(b"\x1b_") => return (format!("got {}\r\n", quote(b).trim_matches('"')).into(), false),
            "keys" | "query" | "mouse" => return (format!("got {}\r\n", quote(b).trim_matches('"')).into(), false),
            "hupless" | "soak" | "hostile" | "scribble" | "tui" => return (Vec::new(), false),
            _ => {}
        }
        if let Some((mut at, mut again, mut page)) = self.blocked.take() {
            let rows = recent().unwrap_or_default();
            let key = match b {
                b"\x0f" => "C-o",
                b"\x1b[B" => "Down",
                _ => std::str::from_utf8(b).unwrap_or(""),
            };
            if let Some(asks) = self.asks_at(key) {
                return (asks.into(), false);
            }
            match b {
                b"\x0f" => page += 1,
                b"\x1b[B" => (at, page) = ((at + 1).min(rows.len().saturating_sub(1)), 0),
                b"\x1b[A" => at = at.saturating_sub(1),
                b"r" => again.extend(rows.get(at).map(|r| r.1.clone())),
                b"\x1b" => {
                    let goes_on = !again.is_empty() && !in_dir("stays");
                    return ((if goes_on { osc7501("working", "") } else { String::new() } + &format!("\x1b[2J\x1b[Hlet go: [{}]\r\n> ", again.join("; "))).into(), false);
                }
                _ => return (format!("\x1b[2J\x1b[Hodd key in the list {}\r\n> ", quote(b)).into(), false),
            }
            self.blocked = Some((at, again, page));
            return (blocked_list(&rows, at, page).into(), false);
        }
        if let Some(mut keys) = self.dialog.take() {
            keys.extend_from_slice(b);
            // Enter, a lone Escape, or what follows C-x, ends it.
            if keys.last() != Some(&b'\r') && b != b"\x1b" && !(keys.len() > 1 && keys[keys.len() - 2] == 0x18) {
                self.dialog = Some(keys);
                return (Vec::new(), false);
            }
            // The first of two questions with the same words: it counts, and the second one stands there at once, with no report between.
            let again = format!("{}/again", std::env::var("PH_DIR").unwrap_or_default());
            if std::fs::rename(&again, again.replace("/again", "/ran-once")).is_ok() {
                self.dialog = Some(Vec::new());
                return (Vec::new(), false);
            }
            // One that does not hear its keys.
            if in_dir("stays") {
                self.dialog = Some(Vec::new());
                return (Vec::new(), false);
            }
            SHOWN.fetch_add(1, Ordering::SeqCst);
            // On a busy Mac the question stands there for a while after its key.
            if std::path::Path::new(&std::env::var("PH_DIR").unwrap_or_default()).join("slowly").exists() {
                std::thread::sleep(Duration::from_millis(1500));
            }
            return ((osc7501("working", "") + &format!("\x1b[2J\x1b[Hpressed {}\r\n", quote(&keys))).into(), false);
        }
        let mut echo = Vec::new();
        if self.held == b"\x1b" {
            self.held.clear(); // that was the Escape key
        }
        for &c in b {
            if self.pastes && (c == 0x1b || !self.held.is_empty()) {
                self.held.push(c);
                if (self.held.len() == 2 && !b"[O".contains(&c)) || (self.held.len() > 2 && !c.is_ascii_digit()) {
                    let was = std::mem::replace(&mut self.pasting, self.held == b"\x1b[200~");
                    self.held.clear();
                    // A question that opens between a message and its Enter: what was pasted stays in the box.
                    let asks = std::path::Path::new(&std::env::var("PH_DIR").unwrap_or_default()).join("asks-at-paste");
                    if was && !self.pasting && std::fs::remove_file(asks).is_ok() {
                        self.dialog = Some(Vec::new());
                        echo.extend_from_slice((osc7501("blocked", "permission:msg=ZWRpdCBtYWluLmdv") + "Allow edit? ").as_bytes());
                    }
                }
                continue;
            }
            if self.pastes && std::mem::take(&mut self.chord) {
                continue;
            }
            match c {
                b'\r' | b'\n' if self.pasting => self.line.push(b'\n'),
                b'\r' | b'\n' => {
                    echo.extend_from_slice(b"\r\n");
                    let line = lossy(&std::mem::take(&mut self.line));
                    if !self.agent && (line.ends_with("; exit") || ["claude", "codex", "copilot"].iter().any(|a| line.starts_with(a))) {
                        out(std::mem::take(&mut echo)); // what comes next is another program's
                    }
                    let (s, exit) = if self.kind == "pictures" { (picture(&line), false) } else { self.run(&line) };
                    echo.extend_from_slice(s.as_bytes());
                    if exit {
                        return (echo, true);
                    }
                }
                0x7f if self.line.pop().is_some() => echo.extend_from_slice(b"\x08 \x08"),
                0x7f => {}
                0x18 if self.pastes => self.chord = true,
                0x17 if self.pastes => {
                    let left = lossy(&self.line).trim_end().rsplit_once(' ').map_or(String::new(), |w| w.0.to_string() + " ");
                    echo.extend_from_slice(format!("\r\x1b[K> {left}").as_bytes());
                    self.line = left.into();
                }
                0x03 | 0x15 if self.pastes => {
                    self.line.clear();
                    echo.extend_from_slice(b"\r\x1b[K> ");
                }
                0x20.. => {
                    self.line.push(c);
                    echo.push(c);
                    if self.agent && self.line == b"/permissions" && recent().is_some() {
                        let rule = "─".repeat(60);
                        echo = self.asks_at("typed").unwrap_or(format!("\r\x1b[K{rule}\r\n❯\u{a0}/permissions\r\n{rule}\r\n")).into();
                    }
                }
                _ => {}
            }
        }
        (echo, false)
    }

    /// Its question, if the file "asks-at" names this moment. What is typed next answers it.
    fn asks_at(&mut self, when: &str) -> Option<String> {
        let file = std::path::Path::new(&std::env::var("PH_DIR").unwrap_or_default()).join("asks-at");
        std::fs::read_to_string(&file).ok().filter(|w| w.trim() == when)?;
        std::fs::remove_file(file).ok()?;
        self.line.clear();
        self.dialog = Some(Vec::new());
        Some(format!("\x1b[2J\x1b[H{}\r\n Bash command\r\n   touch other\r\n Do you want to proceed?\r\n ❯ 1. Yes\r\n   2. No\r\n", "─".repeat(60)))
    }

    fn run(&mut self, line: &str) -> (String, bool) {
        let w: Vec<&str> = line.split_whitespace().collect();
        if !self.agent {
            let s = match w[..] {
                [] => String::new(),
                _ if line.ends_with("; exit") => {
                    use std::os::unix::process::CommandExt;
                    format!("{}\r\n", Command::new("/bin/sh").args(["-c", line]).exec())
                }
                ["exit", ..] => {
                    self.exit_code = w.get(1).map_or(0, |n| atoi(n) as i32);
                    return (String::new(), true);
                }
                ["selfkill", n] => {
                    self.sig = atoi(n) as i32;
                    return (String::new(), true);
                }
                ["agent", ..] => {
                    self.agent = true;
                    if w.len() > 2 {
                        self.session = w[2].to_string();
                    }
                    write_session(&self.session, "");
                    return (format!("agent {} ready\r\n{}> ", self.session, osc7501("idle", "")), false);
                }
                ["flood", n] => {
                    let x = "x".repeat(80);
                    let mut b = String::new();
                    for i in 0..atoi(n) {
                        b.push_str(&format!("line {i:06} {x}\r\n"));
                    }
                    b + "END\r\n"
                }
                ["claude" | "codex" | "copilot", ..] => {
                    use std::os::unix::process::CommandExt;
                    let me = std::env::current_exe().unwrap_or_default();
                    let e = Command::new("/bin/sh").args(["-c", &format!("{line}\nexec '{}' sh", me.display())]).exec();
                    format!("{e}\r\n")
                }
                ["edit", ..] => return ("\x1b[?1049h\x1b[2J\x1b[1;1H~ edit buffer\x1b[5;10Hline five\x1b[3;4H".into(), false),
                ["cd", dir] => match std::env::set_current_dir(dir) {
                    Err(e) => format!("chdir {dir}: {e}\r\n"),
                    Ok(()) => String::new(),
                },
                ["env", name] => {
                    let v = std::env::var_os(name).map_or("(unset)".into(), |v| v.to_string_lossy().into_owned());
                    format!("{name}={v}\r\n")
                }
                ["echo", ..] => w[1..].join(" ") + "\r\n",
                _ => format!("{}: not found\r\n", w[0]),
            };
            return (s + PROMPT, false);
        }
        match line {
            "work" | "y" => self.busy = true,
            "finish" | "fail" => self.busy = false,
            _ => {}
        }
        let took = |l: &str| osc7501("working", "") + &format!("took {} lines: {} | {}\r\n", l.lines().count(), l.lines().next().unwrap_or(""), l.lines().last().unwrap_or(""));
        let s = match line {
            "/permissions" if recent().is_some() => {
                if let Some(asks) = self.asks_at("Enter") {
                    return (asks, false);
                }
                self.blocked = Some((0, Vec::new(), 0));
                let list = blocked_list(&recent().unwrap_or_default(), 0, 0);
                if !in_dir("hangs") {
                    list
                } else {
                    out(list);
                    let _ = std::fs::remove_file(format!("{}/hangs", std::env::var("PH_DIR").unwrap_or_default()));
                    // SAFETY: raise only signals this process, which stands still until somebody sends it SIGCONT.
                    unsafe { libc::raise(libc::SIGSTOP) };
                    String::new()
                }
            }
            _ if line.starts_with("dialog ") => {
                let (file, screen) = (line[7..].to_string(), |t: &str| format!("\x1b[2J\x1b[H{}", t.replace('\n', "\r\n")));
                let mut was = std::fs::read_to_string(&file).unwrap_or_default();
                let first = if was.contains("Run anyway?") { osc7501("done", "") } else { osc7501("blocked", "permission:msg=ZWRpdCBtYWluLmdv") } + &screen(&was);
                self.dialog = Some(Vec::new());
                let mine = SHOWN.fetch_add(1, Ordering::SeqCst) + 1;
                std::thread::spawn(move || {
                    while SHOWN.load(Ordering::SeqCst) == mine {
                        std::thread::sleep(Duration::from_millis(100));
                        let now = std::fs::read_to_string(&file).unwrap_or_default();
                        // Answered meanwhile: what stands there now is the end of it.
                        if now != was && SHOWN.load(Ordering::SeqCst) == mine {
                            out(screen(&now));
                            was = now;
                        }
                    }
                });
                first
            }
            _ if self.busy && (line.starts_with("From ") || line.contains(GIVEN)) => {
                self.queue.push(line.into());
                "queued\r\n".into()
            }
            _ if line.starts_with("From ") || line.contains(GIVEN) => {
                self.busy = true;
                // On a busy Mac it takes a while until the agent says that it works.
                let late = std::fs::read_to_string(format!("{}/late", std::env::var("PH_DIR").unwrap_or_default())).unwrap_or_default();
                if late.is_empty() {
                    return (took(line), false);
                }
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(atoi(late.trim()) as u64));
                    out(osc7501("working", ""));
                });
                took(line).replace(&osc7501("working", ""), "")
            }
            "finish" if !self.queue.is_empty() => {
                self.busy = true;
                osc7501("done", "") + "all done\r\n" + &self.queue.drain(..).map(|l| took(&l)).collect::<String>()
            }
            _ if line.starts_with("task ") => {
                let gap = w.iter().find_map(|w| w.strip_prefix("gap=")).map_or(3000, atoi);
                let ends: Vec<i64> = w[1..].iter().filter(|n| !n.starts_with("gap=")).map(|n| atoi(n)).collect();
                std::thread::spawn(move || turns(&ends, gap));
                String::new()
            }
            _ if line.starts_with("report ") => {
                let field = |f: &str| match f.split_once('=') {
                    Some((k @ ("msg" | "title"), v)) => format!("{k}={}", b64_encode(v.as_bytes())),
                    _ => f.into(),
                };
                format!("\x1b]7501;{}\x1b\\", line[7..].split(',').map(field).collect::<Vec<_>>().join(":"))
            }
            // As Claude Code 2.1.358 was recorded, with the subagent's id and type but not its name.
            _ if w.len() > 2 && w[0] == "asks" => {
                ask_hook(&format!(r#"{{"hook_event_name":"PermissionRequest","agent_id":"{}","agent_type":"general-purpose","tool_name":"Bash","tool_input":{{"command":{}}}}}"#, w[1], quote(w[2..].join(" ").as_bytes())));
                String::new()
            }
            _ if line.starts_with("prompts ") => {
                hook(&format!(r#"{{"hook_event_name":"Notification","notification_type":"permission_prompt","message":{}}}"#, quote(&line.as_bytes()[8..])));
                String::new()
            }
            // As 2.1.357 was recorded: a space that does not break after the mark.
            _ if w.first() == Some(&"box") => format!("{0}\r\n❯\u{a0}{1}\r\n{0}\r\n", "─".repeat(40), w[1..].join(" ")),
            // Copilot in a window whose colours it knows, seen in one that answers as Ghostty does.
            _ if w.first() == Some(&"heavy") => format!("╻{0}\r\n┃ {1}\r\n╹{2}\r\n", "▄".repeat(40), w[1..].join(" "), "▀".repeat(40)),
            // As Copilot 1.0.130 was recorded on 28 December 2026.
            "trust" | "trust help" => {
                let rows = ["Confirm folder trust", "Do you trust the files in this folder?", "❯ 1. Yes", "  2. Yes, and remember this folder for future sessions", "  3. No (Esc)", "↑/↓ to navigate · enter to select · esc to cancel"];
                let rows: String = rows.iter().map(|r| format!("│ {r:<68} │\r\n")).collect();
                format!("╭{0}╮\r\n{rows}╰{0}╯{1}", "─".repeat(70), if line == "trust" { "" } else { "\r\n ? help\r\n" })
            }
            // `permit [ID] TOOL {JSON}`: as Claude Code 2.1.358 asks, seen with the real one on 27 December 2026: its dialog is there
            // at once, while the hook still runs, and what answers first counts. It does not end the hook when its dialog is
            // answered. A subagent that runs behind it shows no dialog.
            _ if line.starts_with("permit ") => {
                let input = line.find('{').map_or("{}", |i| &line[i..]);
                let head: Vec<&str> = line[7..].split('{').next().unwrap_or("").split_whitespace().collect();
                let (tool, child) = (head.last().copied().unwrap_or("Bash").to_string(), if head.len() > 1 { format!(r#""agent_id":"{}","#, head[0]) } else { String::new() });
                let event = format!(r#"{{"hook_event_name":"PermissionRequest",{child}"cwd":"/work/shop","tool_name":"{tool}","tool_input":{input},"permission_suggestions":[{{"type":"addRules"}}]}}"#);
                let v: serde_json::Value = serde_json::from_str(input).unwrap_or_default();
                let about = format!("approve {tool}: {}", v["command"].as_str().or(v["file_path"].as_str()).unwrap_or("").lines().next().unwrap_or(""));
                let words = about.clone();
                std::thread::spawn(move || out(permit(&event, &about)));
                if child.is_empty() { format!("\x1b]7501;state=blocked:kind=permission:msg={}\x1b\\its own dialog? [y/n] ", b64_encode(words.as_bytes())) } else { osc7501("working", "") + "asking\r\n" }
            }
            _ if line.starts_with("needs ") => {
                let bin = std::env::var("PH_BIN").unwrap_or_default();
                match Command::new(bin).args(&w).output() {
                    Ok(o) => String::from_utf8_lossy(&o.stderr).into_owned(),
                    Err(e) => format!("{e}\r\n"),
                }
            }
            // A tool call, as Claude Code runs one: a job of its own with no terminal. Its pid goes to `spawned.pid`, for the
            // test to end it by.
            _ if line.starts_with("spawn ") => {
                let mut c = Command::new("/bin/sh");
                c.args(["-c", &line[6..]]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
                std::os::unix::process::CommandExt::process_group(&mut c, 0);
                match c.spawn() {
                    Ok(mut child) => {
                        let _ = std::fs::write("spawned.pid", child.id().to_string());
                        std::thread::spawn(move || child.wait());
                        String::new()
                    }
                    Err(e) => format!("{e}\r\n"),
                }
            }
            "bg-ask" => osc7501("blocked", "permission:msg=ZWRpdCBtYWluLmdv") + "Allow edit? [y/n] ",
            "work" => osc7501("working", "") + "working...\r\n",
            // The agent's own message rides along base64-encoded, as Claude Code sends it.
            "ask" => osc7501("blocked", "permission:msg=ZWRpdCBtYWluLmdv") + "Allow edit? [y/n] ",
            "y" => osc7501("working", "") + "approved\r\n",
            "finish" => osc7501("done", "") + "all done\r\n> ",
            "fail" => osc7501("error", "") + "failed\r\n> ",
            _ if line.starts_with("rename ") && my_name() != "phfake" => {
                write_name(&self.session, &line[7..]);
                format!("renamed {}\r\n> ", &line[7..])
            }
            // Another conversation in the same process, as after /clear or /new. Without an id it only prints its first line again.
            _ if line == "agent" || line.starts_with("agent --session-id ") => {
                if let Some(id) = line.strip_prefix("agent --session-id ") {
                    self.session = id.into();
                }
                write_session(&self.session, "");
                format!("agent {} ready\r\n{}> ", self.session, osc7501("idle", ""))
            }
            "quit" => {
                self.agent = false;
                return (osc7501("clear", "") + "bye\r\n" + PROMPT, self.kind == "agent");
            }
            "die" => {
                self.agent = false;
                return (format!("^C\r\n{PROMPT}"), self.kind == "agent");
            }
            _ => {
                if self.session.starts_with("unsaid") {
                    write_session(&self.session, line);
                }
                // The real one writes each prompt into its session.
                if self.session.starts_with("served") && my_name() == "codex" {
                    let day = format!("{}/sessions/{}", std::env::var("CODEX_HOME").unwrap_or_default(), now(c"%Y/%m/%d"));
                    let end = format!("-{:0<36}.jsonl", self.session);
                    let file = std::fs::read_dir(day).into_iter().flatten().flatten().map(|e| e.path()).find(|p| p.to_string_lossy().ends_with(&end));
                    let file = file.and_then(|p| std::fs::OpenOptions::new().append(true).open(p).ok());
                    let _ = file.map(|mut f| writeln!(f, "{}", codex_prompt("2026-01-02T03:04:05.000Z", line)));
                }
                format!("said: {line}\r\n> ")
            }
        };
        (s, false)
    }

    /// C-h/C-j/C-k/C-l (legacy bytes or kitty CSI u) move between the two
    /// splits, and past the edge ask ph to move, as vim-tmux-navigator does
    /// with tmux.
    fn editor_keys(&mut self, b: &[u8]) -> String {
        let mut out = String::new();
        let input = lossy(b);
        for (legacy, kitty, dir) in [
            ("\x08", "\x1b[104;5u", "left"),
            ("\x0a", "\x1b[106;5u", "down"),
            ("\x0b", "\x1b[107;5u", "up"),
            ("\x0c", "\x1b[108;5u", "right"),
        ] {
            for _ in 0..input.matches(legacy).count() + input.matches(kitty).count() {
                let in_right = self.line == b"right";
                if dir == "left" && in_right || dir == "right" && !in_right {
                    self.line = dir.into();
                    out.push_str(&format!("split={dir}\r\n"));
                } else {
                    let r = Command::new(std::env::var_os("PH_BIN").unwrap_or_default())
                        .args(["move", dir])
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status();
                    // `<nil>` for success: the workflows look for these words.
                    let r = match r {
                        Ok(s) if s.success() => "<nil>".into(),
                        Ok(s) => s.code().map_or(s.to_string(), |c| format!("exit status {c}")),
                        Err(e) => e.to_string(),
                    };
                    out.push_str(&format!("edge {dir}, ph move: {r}\r\n"));
                }
            }
        }
        if input.contains('\x1c') || input.contains("\x1b[92;5u") {
            out.push_str("got C-backslash\r\n");
        }
        out
    }
}

/// The part of s from start up to end.
fn first_match<'a>(s: &'a str, start: &str, end: &str) -> &'a str {
    let Some(i) = s.find(start) else { return "" };
    s[i..].find(end).map_or("", |j| &s[i..i + j])
}

/// What came back for each question, and how many answers.
fn colours(all: Arc<Mutex<Vec<u8>>>) {
    sleep_ms(1000); // replies come within the second
    let all = lossy(&all.lock().unwrap());
    let mut b = String::new();
    for k in ["10", "11", "12", "4;1"] {
        let start = format!("\x1b]{k};");
        let v = all.split_once(&start).map_or("", |(_, rest)| rest.split(['\x1b', '\x07']).next().unwrap_or(""));
        b.push_str(&format!("osc{k}={v} n={}\r\n", all.matches(&start).count()));
    }
    let cell = first_match(&all, "\x1b[6;", "t").trim_start_matches("\x1b[6;");
    b.push_str(&format!("cell={} n={}\r\n", quote(cell.as_bytes()), all.matches("\x1b[6;").count()));
    out(b);
}

/// The i-th change of a state of the soak's agent, and the burst of rows that comes with it.
fn turn(r: &mut Rng, i: usize) -> String {
    let st = ["working", "blocked", "working", "done", "idle"][i % 5];
    let mut b = osc7501(st, if st == "blocked" { "permission" } else { "" });
    for j in (1..=r.intn(400)).rev() {
        b.push_str(&format!("\x1b[3{}mstep {i}.{j}\x1b[0m {}\r\n", r.intn(8), "y".repeat(r.intn(100))));
    }
    b
}

/// An agent whose changes of a state come back to back, so many for each line that is typed.
fn soak(seed: u64) {
    let mut r = Rng(seed);
    // Fill the history first, so that the memory the soak watches is the
    // daemon's own from the start and not that of histories still filling.
    let fill: String = (0..1500).map(|i| format!("fill {i:05} {}\r\n", "f".repeat(60))).collect();
    out(fill);
    out("ROUND 0\r\n");
    for (round, line) in std::io::stdin().lines().map_while(Result::ok).enumerate() {
        for i in 0..atoi(line.trim()) {
            out(turn(&mut r, i as usize));
        }
        out(format!("ROUND {}\r\n", round + 1)); // all of them are out
    }
}

/// Random bytes, truncated escapes, huge OSC strings, deep scrollback churn;
/// then end any open string, reset, and draw a known screen.
fn hostile(seed: u64) {
    let mut r = Rng(seed);
    for _ in 0..60 {
        match r.intn(7) {
            0 => out(r.bytes(4096)),
            1 => out(["\x1b[", "\x1b]", "\x1bP", "\x1b[?", "\x1b[38;2;", "\x1b]8;;", "\x1b_G", "\x1b[999999999;999999999H"][r.intn(8)]),
            2 => out(format!("\x1b]2;{}\x07", "T".repeat(1 << 20))),
            3 => out(format!("\x1b]8;;http://x/{}\x1b\\link\x1b]8;;\x1b\\", "u".repeat(64 << 10))),
            4 => {
                let mut b = String::new();
                for i in 0..2000 {
                    b.push_str(&format!("churn {i} 漢字😀 \x1b[1;4;7m{}\x1b[0m\r\n", "z".repeat(r.intn(300))));
                }
                out(b);
            }
            5 => out("\x1b[1L\x1b[1M\x1b[r\x1b[5;3r\x1bM\x1bD".repeat(200)),
            _ => out("e\u{301}\u{200d}\u{1F468}\u{200d}\u{1F469}".repeat(500)),
        }
    }
    out("\x1b\\\x07\x18\x1bc"); // end strings, cancel, full reset
    for i in 1..=5 {
        out(format!("KNOWN {i}\r\n"));
    }
    out("HOSTILE DONE");
}

/// What programs do to a screen that is already drawn: write here and there,
/// erase, insert and delete, scroll a part, change only a colour, switch
/// screens. In small writes, so that frames are drawn in between.
fn scribble(seed: u64) {
    let mut r = Rng(seed);
    out("ready ");
    for line in std::io::stdin().lines().map_while(Result::ok) {
        for _ in 0..80 {
            let mut b = String::new();
            for _ in 0..=r.intn(4) {
                b.push_str(&format!("\x1b[{};{}H", 1 + r.intn(20), 1 + r.intn(60)));
                b.push_str(&match r.intn(13) {
                    0 => format!("\x1b[{}K", r.intn(3)),
                    1 => format!("\x1b[{}J", r.intn(2)),
                    2 => format!("\x1b[{}{}", 1 + r.intn(3), ["L", "M", "P", "@", "X", "S", "T"][r.intn(7)]),
                    3 => format!("\x1b[{};{}r\x1b[{}H{}\x1b[r", 2 + r.intn(4), 8 + r.intn(6), 2 + r.intn(12), ["\n\n", "\x1bM\x1bM"][r.intn(2)]),
                    4 => format!("\x1b[48;5;{}m\x1b[K\x1b[0m", r.intn(256)),
                    5 => format!("\x1b[{}m{}\x1b[0m", [1, 3, 4, 7, 9, 31, 42][r.intn(7)], "same".repeat(1 + r.intn(9))),
                    6 => "same".repeat(1 + r.intn(9)),
                    7 => "漢字😀e\u{301}\u{1F468}\u{200d}\u{1F469}".into(),
                    8 => "e\u{302}\u{301}e\u{301}e\u{300}".into(),
                    9 => format!("\x1b[?1049{}", ["h", "l"][r.intn(2)]),
                    10 => "\r\n".repeat(r.intn(9)),
                    // The same letters as above, so that often only the link of a cell changes.
                    11 => format!("\x1b]8;id=x;https://example.com/{}\x1b\\{}\x1b]8;;\x1b\\", r.intn(3), "same".repeat(1 + r.intn(9))),
                    _ => format!("w{}", "rap ".repeat(r.intn(40))),
                });
            }
            out(b);
            sleep_ms(r.intn(4) as u64);
        }
        out(format!("\x1b[1;1Hscribbled {line} "));
    }
}

/// Characters that a terminal may count in more than one way: a wide one, a
/// narrow one made wide by U+FE0F, one narrow by U+FE0E, several joined into
/// one, a flag, a skin tone, a keycap, combining marks, and plain narrow ones.
const ODD: [&str; 16] = ["🌴", "👾", "⚛️", "📂", "🗑️", "⚛", "👨‍💻", "🇩🇪", "👍🏽", "1️⃣", "e\u{301}\u{302}", "漢字", "⏺", "✔️", "❤︎", "☝🏽"];

/// Repaint like Claude Code. The wide characters go to any place, also over the
/// half of another one and to the last column.
fn paint(seed: u64) {
    let mut r = Rng(seed);
    out("ready ");
    for line in std::io::stdin().lines().map_while(Result::ok) {
        for frame in 0..60 {
            let (w, h) = size();
            let (w, h) = (w.max(4) as usize, h.max(8) as usize);
            let mut b = String::from("\x1b[?2026h\x1b[?25l");
            let odd = |r: &mut Rng, n: usize| (0..n).map(|_| ODD[r.intn(ODD.len())].to_string() + ["", " ", "a"][r.intn(3)]).collect::<String>();
            for _ in 0..1 + r.intn(3) {
                b += &match r.intn(11) {
                    // The rest scrolls up over a bottom that stays.
                    0 => format!("\x1b[1;{}r\x1b[{0}H{}\x1b[r", h - 4, "\r\n".repeat(1 + r.intn(3))),
                    1 => format!("\x1b[{};1H\x1b[2K⏺ {}\r\n\x1b[2K  └  {}", 1 + r.intn(h - 5), odd(&mut r, 3), odd(&mut r, 4)),
                    2 => {
                        let row = 1 + r.intn(h - 6);
                        let cell = odd(&mut r, 2);
                        format!("\x1b[{row};3H┌{0}┬{0}┐\x1b[{1};3H│ {cell} │ Left\x1b[K\x1b[{2};3H└{0}┴{0}┘\x1b[K", "─".repeat(8), row + 1, row + 2)
                    }
                    3 => format!("\x1b[{};{}H{}", 1 + r.intn(h - 4), 1 + r.intn(w), ODD[r.intn(ODD.len())]),
                    4 => format!("\x1b[{};{}H{}", 1 + r.intn(h - 4), 1 + r.intn(w), ["x", "\x1b[K", "\x1b[1K", "\x1b[2P", "\x1b[3@", "\x1b[X"][r.intn(6)]),
                    5 => format!("\x1b[{};{}H\x1b[7m{}\x1b[0m", 1 + r.intn(h - 4), 1 + r.intn(w), odd(&mut r, 6)),
                    // The list of its agents: one more in the middle, or the time
                    // and the tokens of all, at their place in the row.
                    6 => format!("\x1b[2;{}r\x1b[{};1H\x1b[L  ◯ general-purpose  Running {}\x1b[r", h - 4, 2 + r.intn(6), odd(&mut r, 1)),
                    7 => (2..8).map(|y| format!("\x1b[{y};30H{frame}s · ↓ {}k", r.intn(999))).collect(),
                    _ => String::new(),
                };
            }
            b += &format!("\x1b[{};1H\x1b[2K{} Working… {frame}", h - 3, ["✻", "✶", "·", "✢"][frame % 4]);
            b += &format!("\x1b[{h};1H\x1b[2K  \x1b[38;2;184;44;255m{}\x1b[0m\x1b[{};3H\x1b[?25h\x1b[?2026l", odd(&mut r, 5), h - 1);
            if r.intn(6) == 0 {
                b += &format!("\x1b]7501;state={}:msg={}\x1b\\", ["working", "blocked:kind=question"][r.intn(2)], b64_encode(odd(&mut r, 7).as_bytes()));
            }
            // Cut anywhere, as a pty does.
            let at = r.intn(b.len());
            let _whole = HALF.lock();
            out(&b.as_bytes()[..at]);
            sleep_ms(r.intn(5) as u64);
            out(&b.as_bytes()[at..]);
        }
        out(format!("\x1b[{};1H\x1b[2Kpainted {line} ", size().1.max(8) - 1));
    }
}

enum Event {
    Resized,
    Input(Vec<u8>),
    Eof,
}

static WIN_PIPE: AtomicI32 = AtomicI32::new(-1);

extern "C" fn on_winch(_: i32) {
    // SAFETY: write(2) is async-signal-safe and the pipe is never closed.
    unsafe { libc::write(WIN_PIPE.load(Ordering::Relaxed), [0u8].as_ptr().cast(), 1) };
}

/// A signal handler may only write to a pipe; a thread turns that into events.
fn watch_size(tx: SyncSender<Event>) {
    let (mut r, w) = std::io::pipe().expect("a pipe");
    use std::os::fd::IntoRawFd;
    WIN_PIPE.store(w.into_raw_fd(), Ordering::Relaxed);
    // SAFETY: the handler only writes to the pipe stored above.
    unsafe { libc::signal(libc::SIGWINCH, on_winch as *const () as libc::sighandler_t) };
    std::thread::spawn(move || {
        while r.read_exact(&mut [0u8]).is_ok() && tx.send(Event::Resized).is_ok() {}
    });
}

/// See `phfake ghostty` at the top.
fn ghostty(argv: &[String]) {
    static RELOADS: AtomicI32 = AtomicI32::new(0);
    extern "C" fn reload(_: libc::c_int) {
        RELOADS.fetch_add(1, Ordering::SeqCst);
    }
    raw_mode();
    let (mut m, mut size) = (0, unsafe { std::mem::zeroed::<libc::winsize>() });
    // SAFETY: forkpty with a window size we own; the child only sets one signal and runs the program.
    let pid = unsafe {
        libc::ioctl(0, libc::TIOCGWINSZ, &mut size);
        libc::forkpty(&mut m, std::ptr::null_mut(), std::ptr::null_mut(), &mut size)
    };
    if pid == 0 {
        use std::os::unix::process::CommandExt;
        let e = Command::new(&argv[0]).args(&argv[1..]).exec();
        eprintln!("{}: {e}", argv[0]);
        std::process::exit(127);
    }
    // SAFETY: a handler that only counts.
    unsafe { libc::signal(libc::SIGUSR2, reload as *const () as libc::sighandler_t) };
    // SAFETY: the pty's end is ours alone.
    let pty = unsafe { File::from_raw_fd(m) };
    let typed = pty.try_clone().expect("a second descriptor");
    std::thread::spawn(move || {
        let (mut b, mut stdin) = ([0; 4096], std::io::stdin());
        while let Ok(n) = stdin.read(&mut b) {
            if n == 0 || (&typed).write_all(&b[..n]).is_err() {
                return;
            }
        }
    });
    std::thread::spawn(|| {
        for told in 1.. {
            while RELOADS.load(Ordering::SeqCst) < told {
                sleep_ms(10);
            }
            let _ = std::fs::OpenOptions::new().create(true).append(true).open("reloads").and_then(|mut f| f.write_all(b"reload\n"));
        }
    });
    let mut b = [0; 4096];
    loop {
        match (&pty).read(&mut b) {
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Ok(0) | Err(_) => break,
            Ok(n) => {
                // Asked for its name, it answers, and not the pane it runs in.
                let asked = b[..n].windows(4).position(|w| w == b"\x1b[>q");
                if asked.is_some() {
                    let _ = (&pty).write_all(b"\x1bP>|ghostty 1.4.0\x1b\\");
                }
                out([&b[..asked.unwrap_or(n)], &b[asked.map_or(n, |i| i + 4)..n]].concat());
            }
        }
    }
    let mut status = 0;
    // SAFETY: our own child.
    unsafe { libc::waitpid(pid, &mut status, 0) };
    std::process::exit(libc::WEXITSTATUS(status));
}

/// What ph starts to keep the Mac awake: only writes down how it was called, a line in `awake`
/// in ph's folder. With `-w PID` it stays until that process ends, its own pid in `awake.pid`.
fn caffeinate(args: &[String]) {
    let dir = std::env::var("PH_DIR").unwrap_or_default();
    let pid = args.iter().position(|a| a == "-w").and_then(|i| args.get(i + 1)?.parse::<i32>().ok());
    if pid.is_some() {
        let _ = std::fs::write(format!("{dir}/awake.pid"), std::process::id().to_string());
    }
    let f = std::fs::OpenOptions::new().create(true).append(true).open(format!("{dir}/awake"));
    let _ = f.and_then(|mut f| f.write_all(format!("caffeinate {}\n", args.join(" ")).as_bytes()));
    let Some(pid) = pid else { return };
    // SAFETY: kill(2) with signal 0 only asks whether the process is there.
    while unsafe { libc::kill(pid, 0) } == 0 {
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// `phfake cut-short CMD...`: runs it, reads the first 5 letters of what it says on stderr and no more, and then kills it. One that says
/// more than a pipe holds is in the middle of that.
fn cut_short(cmd: &[String]) {
    let mut child = Command::new(&cmd[0]).args(&cmd[1..]).stderr(Stdio::piped()).spawn().expect("a program to cut short");
    let (mut said, mut b) = (child.stderr.take().expect("its stderr"), [0; 5]);
    let began = said.read_exact(&mut b).is_ok();
    let runs = matches!(child.try_wait(), Ok(None));
    let _ = child.kill();
    let _ = child.wait();
    println!("began {began}: {}\nstill ran {runs}", lossy(&b));
}

/// Where `phfake as` leaves its commands for the program in a pane, a folder each.
fn asked(pane: &str) -> std::path::PathBuf {
    std::path::Path::new(&std::env::var("PH_DIR").unwrap_or_default()).join("as").join(pane)
}

fn say_as(a: &[String]) -> ! {
    let to = asked(&a[0]);
    let [new, dir, done] = ["new", "go", "done"].map(|n| to.join(format!("{n}-{}", std::process::id())));
    std::fs::create_dir_all(&new).expect("a folder for the command");
    let here = std::env::current_dir().unwrap_or_default().display().to_string();
    std::fs::write(new.join("argv"), [&[here][..], &a[1..]].concat().join("\0")).expect("the command");
    std::fs::rename(&new, &dir).expect("the command");
    for i in 0.. {
        if let Ok(code) = std::fs::read_to_string(done.join("code")) {
            let _ = std::io::stdout().write_all(&std::fs::read(done.join("out")).unwrap_or_default());
            let _ = std::io::stderr().write_all(&std::fs::read(done.join("err")).unwrap_or_default());
            let _ = std::fs::remove_dir_all(&done);
            std::process::exit(atoi(&code) as i32);
        }
        if i == 1000 && dir.exists() {
            eprintln!("phfake as: nothing in pane {} takes a command", a[0]);
            std::process::exit(1);
        }
        sleep_ms(10);
    }
    unreachable!()
}

/// The other end: runs what is left for the pane that this program is in.
fn run_asked() {
    let to = asked(&std::env::var("PH_PANE").unwrap_or_default());
    loop {
        for e in std::fs::read_dir(&to).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("go-")) {
            let [mine, done] = ["run-", "done-"].map(|n| to.join(e.file_name().to_string_lossy().replace("go-", n)));
            // Only one gets it, if an agent runs in a line shell.
            if std::fs::rename(e.path(), &mine).is_err() {
                continue;
            }
            let argv = std::fs::read_to_string(mine.join("argv")).unwrap_or_default();
            let w: Vec<String> = argv.split('\0').map(String::from).collect();
            std::thread::spawn(move || {
                let file = |n: &str| File::create(mine.join(n)).expect("a file for its output");
                let r = Command::new(&w[1]).args(&w[2..]).current_dir(&w[0]).stdin(Stdio::null()).stdout(file("out")).stderr(file("err")).status();
                let _ = std::fs::write(mine.join("code"), r.map_or(127, |s| s.code().unwrap_or(1)).to_string());
                let _ = std::fs::rename(&mine, &done);
            });
        }
        sleep_ms(100);
    }
}

fn in_dir(file: &str) -> bool {
    std::path::Path::new(&std::env::var("PH_DIR").unwrap_or_default()).join(file).exists()
}

fn recent() -> Option<Vec<(String, String)>> {
    let file = std::fs::read(format!("{}/recent", std::env::var("PH_DIR").unwrap_or_default()));
    file.ok().and_then(|b| serde_json::from_slice(&b).ok())
}

/// As Claude Code 2.1.358 draws it, seen on 28 December 2026: seven rows of a call, and with ctrl+o the next ones, the last seven, and the first again.
fn blocked_list(rows: &[(String, String)], at: usize, page: usize) -> String {
    let tabs = "\x1b[2J\x1b[H  Permissions  Recently blocked   Allow   Ask   Deny   Auto mode   Workspace\n\n";
    let Some((_, call)) = rows.get(at) else { return format!("{tabs}  Nothing was blocked recently.\n\n  esc to close\n").replace('\n', "\r\n") };
    let all: String = rows.iter().enumerate().map(|(i, r)| format!("  {} {}. ✘ {}  Auto mode: [Destructive or Unwanted Actions]\n", if i == at { "❯" } else { " " }, i + 1, r.0)).collect();
    // A row of a call ends one before the line does.
    let wide = call.lines().map(|l| l.chars().count()).max().unwrap_or(0);
    let (line, call) = ("╌".repeat(60.max(wide + 4)), call.lines().map(|l| format!("   │ {l}\n")).collect::<Vec<_>>());
    let last = call.len().saturating_sub(7);
    let above = (page % (last.div_ceil(7) + 1) * 7).min(last);
    let cut = match (above, last - above) {
        (0, 0) => String::new(),
        (0, more) => format!("   … +{more} lines (ctrl+o to see more)\n"),
        (_, 0) => format!("   … +{above} lines above (ctrl+o to see the first lines)\n"),
        (_, more) => format!("   … +{more} lines, +{above} above (ctrl+o to see more)\n"),
    };
    let call = call[above..].iter().take(7).cloned().collect::<String>() + &cut;
    format!("{tabs}  Commands auto mode recently blocked. Approving adds no rule.\n\n{all}\n  {line}\n{call}  {line}\n\n  ↑/↓ to navigate · r to retry · enter to approve · esc to close\n").replace('\n', "\r\n")
}

/// In what the host user answers on a card.
const GIVEN: &str = "(Given by the host user";

/// Another number each time a dialog is shown or answered, so that only the one that stands there draws itself again.
static SHOWN: AtomicI32 = AtomicI32::new(0);

/// What a terminal answers by itself, and whether its window is in front: no key. Its place in `b`, 0 if it is something else.
fn answer(b: &[u8]) -> usize {
    let until = |ends: &[&[u8]]| (2..=b.len()).find(|i| ends.iter().any(|e| b[2..*i].ends_with(e))).unwrap_or(0);
    match b {
        [0x1b, b'P' | b']' | b'_', ..] => until(&[b"\x1b\\", b"\x07"]),
        [0x1b, b'[', b'I' | b'O', ..] => 3,
        [0x1b, b'[', rest @ ..] => {
            let n = rest.iter().take_while(|c| b"0123456789;?>$".contains(c)).count();
            let last = rest.get(n).copied().unwrap_or(0);
            if rest.first().is_some_and(|c| b"?>".contains(c)) || b"Rt".contains(&last) || last == b'y' && n > 0 && rest[n - 1] == b'$' { n + 3 } else { 0 }
        }
        _ => 0,
    }
}

fn play(tape: &str) {
    raw_mode();
    let dir = std::env::var("PH_DIR").unwrap_or_default();
    let note = |s: String| {
        let _ = std::fs::OpenOptions::new().create(true).append(true).open(format!("{dir}/tape-notes")).and_then(|mut f| writeln!(f, "{s}"));
    };
    let keys = |b: &[u8]| {
        let (mut i, mut k) = (0, Vec::new());
        while i < b.len() {
            match answer(&b[i..]) {
                0 => { k.push(b[i]); i += 1 }
                n => i += n,
            }
        }
        k
    };
    let (mut got, mut n) = (Vec::new(), 0);
    for l in lossy(&std::fs::read(tape).unwrap_or_default()).lines() {
        let v: serde_json::Value = serde_json::from_str(l).unwrap_or_default();
        let b = b64_decode(v[1].as_str().unwrap_or("").as_bytes());
        match v[0].as_str() {
            Some("out") => out(&b),
            Some("hook") => {
                let h: serde_json::Value = serde_json::from_slice(&b).unwrap_or_default();
                request(&serde_json::json!({"op": "hook", "pane": std::env::var("PH_PANE").unwrap_or_default(), "text": h["text"], "a": h["a"], "name": h["name"], "data": b64_encode(h["says"].as_str().unwrap_or("").as_bytes())}));
            }
            Some("in") => {
                let want = keys(&b);
                while keys(&got).len() < want.len() {
                    let mut more = [0u8; 4096];
                    match std::io::stdin().read(&mut more) {
                        Ok(m @ 1..) => got.extend_from_slice(&more[..m]),
                        _ => return,
                    }
                }
                if want.is_empty() {
                    continue;
                }
                n += 1;
                let have = keys(&got);
                got = have[want.len()..].to_vec();
                if !have.starts_with(&want) {
                    note(format!("key {n}: the real one got {}, here came {}", quote(&want), quote(&have[..want.len()])));
                }
            }
            _ => {}
        }
    }
    note(format!("played to its end, {n} times keys"));
    while std::io::stdin().read(&mut [0; 4096]).is_ok_and(|n| n > 0) {}
}

/// One request to ph from this very process, as docs/protocol.md has it.
fn request(req: &serde_json::Value) -> String {
    let ask = || -> std::io::Result<Vec<u8>> {
        let mut s = std::os::unix::net::UnixStream::connect(std::env::var("PH_SOCK").unwrap_or_default())?;
        let b = req.to_string();
        s.write_all(&[b"J", &(b.len() as u32).to_be_bytes()[..], b.as_bytes()].concat())?;
        let mut got = Vec::new();
        s.read_to_end(&mut got)?;
        Ok(got)
    };
    let v: serde_json::Value = ask().ok().and_then(|g| serde_json::from_slice(g.get(5..)?).ok()).unwrap_or_default();
    format!("{}{}", v["text"].as_str().unwrap_or(""), v["err"].as_str().unwrap_or(""))
}

/// A Floor whose answers are behind C-a: it names the letters of the file `letters`, `E` for Enter, again when that changes, and says all that
/// arrives. Only a `y` with ph's sign on it (docs/protocol.md, `answer`) is a yes to the first question, whether its buttons glow or not.
fn floor_keys() {
    raw_mode();
    std::thread::spawn(|| {
        let mut was = None;
        loop {
            let now = std::fs::read_to_string("letters").unwrap_or_default();
            if was.as_ref() != Some(&now) {
                out(format!("takes [{}]\r\n", request(&serde_json::json!({"op": "answer", "text": "ready", "data": b64_encode(now.trim().replace('E', "\r").as_bytes())})).replace('\r', "E")));
                was = Some(now);
            }
            std::thread::sleep(Duration::from_millis(30));
        }
    });
    let mut sign = String::new();
    for b in std::io::stdin().lock().bytes().map_while(Result::ok) {
        if b == 0x1b || !sign.is_empty() {
            sign.push(b as char);
            if b != b'~' && sign.len() < 7 {
                continue;
            }
        }
        let said = match std::mem::take(&mut sign).as_str() {
            "" => format!("plain {}", (b as char).escape_default()),
            "\x1b[9001~" => "glow".into(),
            "\x1b[9000~" => "dark".into(),
            "\x1b[9121~" => {
                let asks: serde_json::Value = std::fs::read(std::env::var("PH_ASKS").unwrap_or_default()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
                format!("yes: {}", request(&serde_json::json!({"op": "answer", "text": "yes", "name": asks[0]["code"], "data": b64_encode(asks[0]["text"].as_str().unwrap_or("").as_bytes())})))
            }
            "\x1b[9013~" => "send".into(),
            s => format!("sign {}", s.escape_default()),
        };
        out(said + "\r\n");
    }
}

fn floor() {
    if std::path::Path::new("letters").exists() {
        return floor_keys();
    }
    if !std::path::Path::new("mute").exists() {
        request(&serde_json::json!({"op": "answer", "text": "ready"}));
    }
    println!("FLOOR");
    let mut title = "New work".to_string();
    // `2 A,B` answers both with the one key of that line.
    let each = |l: String| match l.split_once(' ') {
        Some((w, panes)) if w.starts_with(|c: char| c.is_ascii_digit()) => panes.split(',').map(|p| format!("{w} {p}")).collect::<Vec<_>>(),
        _ => vec![l],
    };
    for line in std::io::stdin().lines().map_while(Result::ok).flat_map(each) {
        // What a program sends can have more than one line: \n in it.
        let line = line.replace("\\n", "\n");
        let (word, why) = line.split_once(' ').unwrap_or((&line, ""));
        // yes@ID and no@ID: the same with an id. A number is the answer with that number.
        let option = |w: &str| w.parse::<usize>().is_ok();
        let (word, given) = word.split_once('@').filter(|w| ["yes", "no"].contains(&w.0) || option(w.0)).unwrap_or((word, ""));
        let asks = || std::fs::read(std::env::var("PH_ASKS").unwrap_or_default()).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).unwrap_or_default();
        // `yes PANE` is for the question of that pane, else for the first.
        let all = asks();
        let q = all.as_array().and_then(|a| a.iter().find(|q| q["pane"] == why)).unwrap_or(&all[0]).clone();
        if word == "late" {
            println!("late: read");
            // A minute at most, or it stays when its workflow has failed.
            (0..1200).take_while(|_| !in_dir("late-goes")).for_each(|_| sleep_ms(50));
        }
        let text = q["text"].as_str().unwrap_or("").to_string() + if word == "wrong" { " " } else { "" };
        let req = serde_json::json!({"op": "answer", "id": given, "name": q["code"].as_str().unwrap_or("none"), "text": if word == "no" || option(word) { word } else { "yes" }, "title": why, "data": b64_encode(text.as_bytes())});
        if word == "enter-ready" {
            println!("enter-ready: {:?}", request(&serde_json::json!({"op": "enter", "text": "ready"})));
            continue;
        }
        if word == "title" {
            title = why.into();
            continue;
        }
        if word == "enter" || word.starts_with("enter@") {
            let w: Vec<&str> = why.splitn(4, ' ').collect();
            println!("entered: {}", request(&serde_json::json!({"op": "enter", "id": word.split('@').nth(1).unwrap_or(""), "session": word.split('@').nth(2).unwrap_or(""), "pane": w[0], "name": w[1], "text": w[2], "title": title, "data": b64_encode(w[3].as_bytes())})));
            continue;
        }
        if let Some(id) = word.strip_prefix("send@") {
            let ms = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
            let began = ms();
            let said = request(&serde_json::json!({"op": "floor", "id": id, "text": why}));
            let file: serde_json::Value = std::fs::read(std::env::var("PH_ANSWERS").unwrap_or_default()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
            let state = file["answers"].as_array().into_iter().flatten().find(|a| a["id"] == id).map_or("not there".into(), |a| a["state"].as_str().unwrap_or("").to_string());
            let _ = std::fs::OpenOptions::new().create(true).append(true).open("sent").and_then(|mut f| writeln!(f, "{id} {began}"));
            println!("sent {id}: {said}, in the file: {state}");
            continue;
        }
        if let Some(id) = word.strip_prefix("run@") {
            let o = Command::new("/bin/sh").args(["-c", "printf %s \"$1\" | \"$PH_BIN\" floor --id \"$0\" 2>&1", id, why]).output();
            println!("ran {id}: {}", o.map(|o| lossy(&o.stdout)).unwrap_or_default());
            continue;
        }
        if word == "child" {
            let o = Command::new(std::env::var("PH_BIN").unwrap_or_default()).args(["do", &std::env::var("PH_SOCK").unwrap_or_default(), &req.to_string()]).output();
            println!("child: {}", o.map(|o| lossy(&o.stdout) + &lossy(&o.stderr)).unwrap_or_default());
        } else {
            println!("{word}: {}", request(&req));
        }
    }
}

pub fn main() {
    if std::env::args().nth(1).is_some_and(|a| a == "floor") {
        return floor();
    }
    let mut argv: Vec<String> = std::env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
    if let Some(a0) = argv.first_mut() {
        // Only the battery's copy has that folder (run_fake).
        let _ = File::create(std::path::Path::new(a0).with_file_name(format!("pids/{}", std::process::id())));
        *a0 = "fake".into();
    }
    if argv.get(1).is_some_and(|a| a == "transcript") {
        return transcript(&argv[2..], &std::env::var("STORE").unwrap_or(argv.get(2).cloned().unwrap_or_default()));
    }
    if argv.get(1).is_some_and(|a| a == "ghostty") {
        return ghostty(&argv[2..]);
    }
    if argv.get(1).is_some_and(|a| a == "loginwindow") {
        for pid in &argv[2..] {
            // SAFETY: a signal to a process that the workflow started.
            unsafe { libc::kill(atoi(pid) as i32, libc::SIGTERM) };
        }
        return sleep_ms(1000); // whom the signal is from can only be seen while it is there
    }
    if argv.get(1).is_some_and(|a| a == "helper") {
        return sleep_ms(argv.get(2).map_or(0, |ms| atoi(ms)) as _);
    }
    if argv.get(1).is_some_and(|a| a == "cut-short") && argv.len() > 2 {
        return cut_short(&argv[2..]);
    }
    if argv.get(1).is_some_and(|a| a == "as") && argv.len() > 3 {
        say_as(&argv[2..]);
    }
    let name = my_name();
    if name == "caffeinate" {
        return caffeinate(&argv[1..]);
    }
    let agent = ["claude", "codex", "copilot"].contains(&name.as_str());
    if argv.get(1).is_some_and(|a| a == "play") {
        return play(argv.get(2).map_or("", |t| t));
    }
    // `claude auth status`, which ph asks in the phantom's hook, is an answer and no session.
    if agent && argv.get(1).is_some_and(|a| a == "auth") {
        return println!("{{\"loggedIn\":true}}");
    }
    // All it was started with, for a workflow to read: the pane shows only what was typed.
    if agent {
        let of = |n: &str| std::env::var(n).unwrap_or_default();
        let _ = write_file(&format!("{}/told-args-{}", of("PH_DIR"), of("PH_PANE")), argv[1..].join("|").as_bytes(), 0o600);
    }
    // ph's hook for Codex, which is not the text of the level.
    if let Some(i) = argv.windows(2).position(|w| w[0] == "-c" && w[1].starts_with("hooks.")).filter(|_| agent) {
        argv.drain(i..i + 2);
    }
    for option in ["--model", "--name", "--settings", "--plugin-dir"] {
        if let Some(i) = argv.iter().position(|a| a == option).filter(|_| agent) {
            argv.drain(i..i + 2);
        }
    }
    // What ph adds to the system prompt: kept beside the socket for a workflow to read, as told-PANE.
    if let Some(i) = argv.iter().position(|a| a == "--append-system-prompt" || a == "-c").filter(|i| agent && argv.len() > i + 1) {
        let said: Vec<String> = argv.drain(i..i + 2).collect();
        let of = |n: &str| std::env::var(n).unwrap_or_default();
        let _ = write_file(&format!("{}/told-{}", of("PH_DIR"), of("PH_PANE")), said[1].as_bytes(), 0o600);
    }
    let mut f = FakeProg { kind: argv.get(1).cloned().unwrap_or("sh".into()), ..Default::default() };
    // Started under an agent's name with no mode (`claude --resume S`, as a
    // shell would after a restore): be the agent.
    if agent && argv.get(1).is_none_or(|a| a.starts_with('-')) {
        f.kind = "agent".into();
    }
    if name == "copilot" && argv.len() > 2 && argv[1] == "-i" {
        argv.remove(1); // what follows is the prompt; without -i it is a command
        f.kind = argv[1].clone();
    }
    if let Some(id) = argv.iter().find_map(|a| a.strip_prefix("--resume=")) {
        (f.session, f.resumed) = (id.into(), true);
    }
    if let Some(id) = argv.iter().find_map(|a| a.strip_prefix("--session-id=")) {
        f.session = id.into();
    }
    let own = format!("{}/session-state/{}", std::env::var("COPILOT_HOME").unwrap_or_default(), f.session);
    if name == "copilot" && !f.resumed && !f.session.is_empty() && std::path::Path::new(&own).is_dir() && !std::path::Path::new(&own).join("events.jsonl").exists() {
        println!("Error: session {} has no saved events to resume.", f.session);
        std::process::exit(1);
    }
    if name == "copilot" && f.resumed && !std::path::Path::new(&own).join("events.jsonl").exists() {
        println!("Error: No session, task, or name matched '{}'.", f.session);
        std::process::exit(1);
    }
    if name == "codex" && argv.len() > 2 && argv[1] == "resume" {
        // codex resume ID
        (f.kind, f.session, f.resumed) = ("agent".into(), argv[2].clone(), true);
    }
    const KINDS: [&str; 13] = ["sh", "agent", "keys", "keylog", "mouse", "query", "hupless", "colours", "editor", "soak", "hostile", "scribble", "tui"];
    if agent && f.kind != "agent" && !KINDS.contains(&f.kind.as_str()) {
        (f.kind, f.prompt) = ("agent".into(), argv[1].clone());
        f.session = f.prompt.split_whitespace().find_map(|w| w.strip_prefix("id=")).unwrap_or("").into();
    }
    for w in argv.windows(2).skip(1) {
        if w[0] == "--session-id" || w[0] == "--resume" {
            f.session = w[1].clone();
        }
    }
    // What comes after the session is a prompt to go on with.
    if let Some(i) = argv.iter().position(|a| a == "--resume" || a == "resume").filter(|_| agent) {
        f.prompt = argv.get(i + 2).filter(|p| !p.starts_with('-')).cloned().unwrap_or_default();
    } else if let Some(i) = argv.iter().position(|a| a == "--session-id").filter(|_| name == "claude") {
        f.prompt = argv.get(i + 2).filter(|p| p.contains(' ')).cloned().unwrap_or_default();
    } else if f.resumed && argv.get(2).is_some_and(|a| a == "-i") {
        f.prompt = argv.get(3).cloned().unwrap_or_default();
    }
    if name == "claude" && argv.iter().any(|a| a == "--resume") {
        let store = std::env::var("CLAUDE_CONFIG_DIR").unwrap_or_default();
        if !store.is_empty() && (f.session.starts_with("lost") || !has_transcript(&store, &f.session)) {
            println!("No conversation found with session ID: {}", f.session);
            std::process::exit(1);
        }
    }
    raw_mode();
    std::thread::spawn(run_asked);
    let (tx, rx) = sync_channel(0);
    // Listen for size changes before reading the size, or a change between
    // the two is lost and the title keeps the old size for ever.
    watch_size(tx.clone());
    (f.cols, f.rows) = size();
    if f.kind == "hupless" {
        // SAFETY: ignoring a signal runs no code of ours.
        unsafe {
            libc::signal(libc::SIGHUP, libc::SIG_IGN);
            libc::signal(libc::SIGTERM, libc::SIG_IGN);
        }
    }
    // As Claude Code does with a long or an old conversation: no hook has run yet, so ph hears of no state.
    if name == "claude" && f.session.starts_with("dialog") && argv.iter().any(|a| a == "--resume") {
        out("Resume this conversation?\r\n  1. From a summary\r\n  2. All of it\r\n  3. Don't ask again\r\n");
        let mut key = [0u8; 1];
        while key[0] != b'\r' && matches!(std::io::stdin().read(&mut key), Ok(n) if n > 0) {}
    }
    // Its questions as its 2.1.358 draws them: before an old conversation, and what the file "start-SESSION" in PH_DIR has, a line each, with
    // "- " before an answer and "* " before the marked one. No state is reported while they stand there. The modes are those that it turns on before each, and off after.
    let old = "This session is 11h old and 692.4k tokens.\n\nResuming the full session uses a lot of your usage limits. Resuming from a summary uses less.\n\n* Resume from summary (instant, recommended)\n- Resume full session as-is\n- Don't ask again\n\nenter to confirm · esc to cancel";
    let back = f.session.starts_with("aged") && argv.iter().any(|a| a == "--resume");
    let start = if back { Some(old.to_string()) } else { std::env::var("PH_DIR").ok().and_then(|d| std::fs::read_to_string(format!("{d}/start-{}", f.session)).ok()) };
    if let Some(q) = start.filter(|_| name == "claude") {
        let words: Vec<&str> = q.lines().filter_map(|l| l.strip_prefix("- ").or(l.strip_prefix("* "))).collect();
        let (mut at, mut key) = (q.lines().filter(|l| l.starts_with("- ") || l.starts_with("* ")).position(|l| l.starts_with("* ")).unwrap_or(0), [0u8; 8]);
        out("\x1b[?2004h\x1b[?2031h\x1b[?1004h");
        loop {
            let mut n = 0;
            let rows: String = q.lines().map(|l| match l.strip_prefix("- ").or(l.strip_prefix("* ")) {
                Some(w) => {
                    n += 1;
                    let mark = if n == at + 1 { '❯' } else { ' ' };
                    if back { format!("  {mark} {n}. {w}\r\n") } else { format!(" {mark} {w}\r\n") }
                }
                None => format!("{}{l}\r\n", if back { "  " } else { " " }),
            }).collect();
            out(format!("\x1b[2J\x1b[H{}\r\n{rows}", "─".repeat(f.cols.max(10) as usize)));
            // Keys that came together are each their own.
            let n = std::io::stdin().read(&mut key).unwrap_or(0);
            for k in key[..n].iter().filter(|k| b"AB".contains(k)) {
                at = if *k == b'A' { at.saturating_sub(1) } else { (at + 1).min(words.len().saturating_sub(1)) };
            }
            if n == 0 || key[..n].contains(&b'\r') {
                break;
            }
        }
        out(format!("\x1b[?1004l\x1b[?2031l\x1b[?2004l\x1b[2J\x1b[Hchose: {}\r\n", words.get(at).unwrap_or(&"")));
    }
    let hello = f.start(&argv);
    out(hello);
    let seed = argv.get(2).map_or(1, |s| atoi(s) as u64);
    match f.kind.as_str() {
        "colours" => {
            let all = f.all.clone();
            std::thread::spawn(move || colours(all));
        }
        "soak" => {
            return soak(seed); // reads what is typed itself
        }
        "scribble" | "tui" => {
            let tui = f.kind == "tui";
            std::thread::spawn(move || {
                if tui { paint(seed) } else { scribble(seed) } // reads what is typed itself, until there is no more
                std::process::exit(0);
            });
            while rx.recv().is_ok() {
                (f.cols, f.rows) = size();
                let _whole = HALF.lock();
                out(f.title());
            }
        }
        "hostile" => {
            std::thread::spawn(move || hostile(seed));
        }
        _ => {}
    }
    std::thread::spawn(move || {
        // As large as the buffer of stdin, so nothing stays behind in that.
        let mut b = [0u8; 8192];
        loop {
            // As the agents do: a read that waits would take the first key also while this program is stopped.
            // SAFETY: one pollfd on the stack.
            unsafe { libc::poll(&mut libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 }, 1, -1) };
            while in_dir("deaf") && !in_dir("hears") {
                sleep_ms(50);
            }
            let e = match std::io::stdin().read(&mut b) {
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Ok(n) if n > 0 => Event::Input(b[..n].to_vec()),
                _ => Event::Eof,
            };
            let end = matches!(e, Event::Eof);
            if tx.send(e).is_err() || end {
                return;
            }
        }
    });
    while let Ok(e) = rx.recv() {
        match e {
            Event::Resized => {
                (f.cols, f.rows) = size();
                out(f.title());
            }
            Event::Eof => {
                if f.kind != "hupless" {
                    return;
                }
                loop {
                    std::thread::park(); // a program that does not notice its terminal went away
                }
            }
            Event::Input(b) => {
                let (s, exit) = f.input(&b);
                out(s);
                if exit {
                    if f.sig != 0 {
                        // SAFETY: plain signal calls on ourselves. Back to the
                        // default first, because Rust's runtime ignores
                        // SIGPIPE and catches SIGSEGV and SIGBUS.
                        unsafe {
                            libc::signal(f.sig, libc::SIG_DFL);
                            libc::kill(libc::getpid(), f.sig);
                        }
                        sleep_ms(1000);
                    }
                    std::process::exit(f.exit_code);
                }
            }
        }
    }
}
