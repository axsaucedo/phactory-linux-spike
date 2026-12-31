// phactory-notify: the little app that shows ph's notifications. macOS lets only an
// app bundle with an identifier of its own post them, and names the notifications
// and their entry in System Settings after it, so ph cannot do it itself.
//
// It decides nothing: the daemon says what to show (src/notify.rs in ph). It
// runs once per notification and leaves. When a notification is clicked macOS starts it
// again, with no arguments, and it asks the daemon to focus the pane and
// Ghostty to bring the window with ph to the front. So nothing has to stay running, and a click works
// after the daemon was restarted.
//
//   phactory-notify post ID PANE SOCK SOUND TITLE BODY   show a notification, in place of the last with this ID
//   phactory-notify clear ID...          take those notifications away; `all` for every one
//   phactory-notify ask                  have macOS ask the owner for permission, and wait for the answer
//   phactory-notify status               the permission, without asking
//   phactory-notify list                 the notifications in Notification Centre now
//   phactory-notify click TARGET         what a click on a notification does; TARGET is PANE@SOCK
//   phactory-notify                      started by macOS for a click
//
// Two more things for `post`, which not every notification has, come in the
// environment: PH_BANNER_SUBTITLE and
// PH_BANNER_BUTTON, the words of a button that does what a click does.
//
// With PH_NOTIFY_DRY=FILE it writes a line to FILE instead of asking macOS
// or Ghostty for anything, so that a test shows nothing on the screen.
// PH_NOTIFY_REFUSED=1 is then a macOS that does not let us control Ghostty.
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// All that speaks to macOS.
#[cfg(target_os = "macos")]
mod mac;
/// Elsewhere it only notes what it would have shown, which is what the tests of ph read.
#[cfg(not(target_os = "macos"))]
mod mac {
    pub fn run(_: &[&str]) -> Result<(), String> {
        Err("notifications are shown only on a Mac so far".into())
    }
    pub fn run_script(_: &str) -> Result<(), (i32, String)> {
        Err((0, "there is no Ghostty to ask".into()))
    }
}

const GHOSTTY: &str = "com.mitchellh.ghostty";
/// macOS's error for "may not control this app" (errAEEventNotPermitted).
const REFUSED: i32 = -1743;
/// Longest any one call to macOS may take.
const PATIENCE: Duration = Duration::from_secs(5);

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    let done = match a[..] {
        ["click", target] => {
            click(target);
            Ok(())
        }
        _ if dry(&a.join("\t")) => Ok(()),
        _ => mac::run(&a),
    };
    if let Err(e) = done {
        eprintln!("phactory-notify: {e}");
        std::process::exit(1);
    }
}

/// In a test: note what would have been done. False when this is no test.
fn dry(line: &str) -> bool {
    let Some(file) = std::env::var_os("PH_NOTIFY_DRY") else { return false };
    let f = std::fs::OpenOptions::new().create(true).append(true).open(file);
    let more: String = [extra("SUBTITLE"), extra("BUTTON")].iter().filter(|w| !w.is_empty()).map(|w| format!("\t{w}")).collect();
    // One write for the line, so two of us at once do not mix theirs.
    let _ = f.and_then(|mut f| f.write_all(format!("{line}{more}\n").as_bytes()));
    true
}

/// What the environment says of a notification, empty if nothing.
fn extra(what: &str) -> String {
    std::env::var(format!("PH_BANNER_{what}")).unwrap_or_default()
}

/// Focus the pane, then bring its window to the front: in this order it comes
/// up with the pane already in it. If Ghostty will not say which window that is,
/// `open` does what a click in the Dock does, which needs no permission.
fn click(target: &str) {
    if let Some((pane, sock)) = target.split_once('@') {
        match focus(pane, sock) {
            Ok(tty) if !tty.is_empty() => {
                let done = raise(&tty);
                let why = match &done {
                    Ok(()) => "",
                    Err((REFUSED, _)) => "refused",
                    Err((_, e)) => e,
                };
                // `ph notify` says it.
                let _ = ask_daemon(sock, &format!(r#"{{"op":"clicked","text":"{}"}}"#, plain(why)));
                if done.is_ok() {
                    return;
                }
            }
            Ok(_) => {} // no window of ph's in Ghostty
            // The daemon may be gone, or the pane: Ghostty still comes forward.
            Err(e) => eprintln!("phactory-notify: cannot focus {pane}: {e}"),
        }
    }
    if !dry(&format!("open\t{GHOSTTY}")) {
        let _ = std::process::Command::new("/usr/bin/open").args(["-b", GHOSTTY]).status();
    }
}

/// Have Ghostty focus the terminal on this device, which brings its window, tab
/// and split to the front. The first time macOS asks the owner whether we may,
/// and this waits for his answer. On the main thread only, as NSAppleScript is.
/// The error is its number and what it says.
fn raise(tty: &str) -> Result<(), (i32, String)> {
    let script = format!(r#"tell application id "{GHOSTTY}" to focus (first terminal whose tty is "{}")"#, plain(tty));
    if dry(&format!("script\t{script}")) {
        return if std::env::var_os("PH_NOTIFY_REFUSED").is_some() { Err((REFUSED, String::new())) } else { Ok(()) };
    }
    mac::run_script(&script)
}

/// Text that can stand between quotes, in JSON and in AppleScript.
fn plain(s: &str) -> String {
    s.chars().filter(|c| !c.is_control() && !matches!(c, '"' | '\\')).collect()
}

/// Focus the pane. The answer is the terminal device of the Ghostty window that
/// shows it, empty if none does.
fn focus(pane: &str, sock: &str) -> std::io::Result<String> {
    let reply = ask_daemon(sock, &format!(r#"{{"op":"focus","pane":"{}"}}"#, plain(pane)))?;
    // A device's name has nothing in it that JSON writes in another way.
    Ok(reply.split_once(r#""text":""#).and_then(|(_, t)| t.split_once('"')).map(|(t, _)| t.to_string()).unwrap_or_default())
}

/// One request to the daemon (docs/protocol.md section 2). It says no
/// protocol version: a click counts whichever ph runs by then.
fn ask_daemon(sock: &str, req: &str) -> std::io::Result<String> {
    let mut s = UnixStream::connect(sock)?;
    s.set_read_timeout(Some(PATIENCE))?;
    s.write_all(b"J")?;
    s.write_all(&(req.len() as u32).to_be_bytes())?;
    s.write_all(req.as_bytes())?;
    let mut reply = Vec::new();
    s.read_to_end(&mut reply)?;
    let reply = String::from_utf8_lossy(&reply[5.min(reply.len())..]).into_owned();
    if reply.contains(r#""ok":true"#) { Ok(reply) } else { Err(std::io::Error::other(reply)) }
}
