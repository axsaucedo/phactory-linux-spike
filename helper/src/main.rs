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
use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AllocAnyThread, class, define_class, msg_send, sel};
use objc2_foundation::{NSAppleScript, NSAppleScriptErrorMessage, NSAppleScriptErrorNumber, NSArray, NSBundle, NSDictionary, NSError, NSSet, NSString};
use objc2_user_notifications::*;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

// Only for NSApplication: without its event loop macOS does not hand over a
// click that started us.
#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {}

/// The key under which a notification carries PANE@SOCK for its click.
const TARGET: &str = "target";
/// The kind of notification that has a button. macOS wants the kinds named first.
const KIND: &str = "button";
const GHOSTTY: &str = "com.mitchellh.ghostty";
/// macOS's error for "may not control this app" (errAEEventNotPermitted).
const REFUSED: i32 = -1743;
/// Longest any one call to macOS may take.
const PATIENCE: Duration = Duration::from_secs(5);
/// How long the owner has to answer the question for permission.
const ANSWER: Duration = Duration::from_secs(120);

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = a.iter().map(String::as_str).collect();
    let done = match a[..] {
        ["click", target] => {
            click(target);
            Ok(())
        }
        _ if dry(&a.join("\t")) => Ok(()),
        // Without a bundle the notification centre throws, which would only
        // say "abort".
        _ if NSBundle::mainBundle().bundleIdentifier().is_none() => Err("this runs only inside its app bundle (make helper)".into()),
        ["post", id, pane, sock, sound, title, body] => post(id, &format!("{pane}@{sock}"), sound == "sound", title, body),
        ["clear", ref ids @ ..] => clear(ids),
        ["ask"] => ask(),
        ["status"] => status().map(|s| println!("{}", s.1)),
        ["list"] => list(),
        [] => wait_for_click(),
        _ => Err("see the top of helper/src/main.rs for what to say".into()),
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

fn centre() -> Retained<UNUserNotificationCenter> {
    UNUserNotificationCenter::currentNotificationCenter()
}

/// The permission: whether we may post, and in words.
fn status() -> Result<(bool, String), String> {
    let (tx, rx) = channel();
    let got = RcBlock::new(move |s: NonNull<UNNotificationSettings>| {
        // SAFETY: macOS passes settings that live as long as this call.
        let s = unsafe { s.as_ref() };
        let auth = s.authorizationStatus();
        let ok = matches!(auth, UNAuthorizationStatus::Authorized | UNAuthorizationStatus::Provisional);
        let word = match auth {
            UNAuthorizationStatus::NotDetermined => "not asked yet",
            UNAuthorizationStatus::Denied => "denied",
            UNAuthorizationStatus::Provisional => "allowed, but only in Notification Centre",
            _ if s.alertSetting() == UNNotificationSetting::Enabled => "allowed",
            _ => "allowed, but notifications are off",
        };
        let _ = tx.send((ok, word.to_string()));
    });
    centre().getNotificationSettingsWithCompletionHandler(&got);
    rx.recv_timeout(PATIENCE).map_err(|_| "macOS did not say whether we may post".into())
}

/// Ask, and wait for the owner. The first answer macOS gives can be a "no"
/// while its question is still on the screen, so the settings decide.
fn ask() -> Result<(), String> {
    let options = UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound;
    let (tx, rx) = channel();
    let answered = RcBlock::new(move |_: Bool, e: *mut NSError| {
        // SAFETY: null, or an error that lives as long as this call.
        let _ = tx.send(unsafe { e.as_ref() }.map(|e| e.localizedDescription().to_string()));
    });
    centre().requestAuthorizationWithOptions_completionHandler(options, &answered);
    let until = Instant::now() + ANSWER;
    let (mut said, mut error) = (None, None);
    loop {
        if let Ok(e) = rx.try_recv() {
            (said, error) = (Some(Instant::now()), e);
        }
        let (ok, word) = status()?;
        // A "no" is believed once it has stood for a while.
        let settled = said.is_some_and(|t| t.elapsed() > Duration::from_secs(20)) || (word == "denied" && said.is_some_and(|t| t.elapsed() > Duration::from_secs(2)));
        if ok || settled || Instant::now() > until {
            println!("{word}");
            return match error {
                Some(e) if !ok => Err(e),
                _ => Ok(()),
            };
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn post(id: &str, target: &str, sound: bool, title: &str, body: &str) -> Result<(), String> {
    let (ok, word) = status()?;
    if !ok {
        return Err(format!("macOS does not let us post: {word}"));
    }
    let c = UNMutableNotificationContent::new();
    c.setTitle(&NSString::from_str(title));
    c.setSubtitle(&NSString::from_str(&extra("SUBTITLE")));
    c.setBody(&NSString::from_str(body));
    let button = extra("BUTTON");
    if !button.is_empty() {
        // In front, as a click is: then macOS lets us bring Ghostty forward.
        let go = UNNotificationAction::actionWithIdentifier_title_options(&NSString::from_str("go"), &NSString::from_str(&button), UNNotificationActionOptions::Foreground);
        let kind = UNNotificationCategory::categoryWithIdentifier_actions_intentIdentifiers_options(&NSString::from_str(KIND), &NSArray::from_retained_slice(&[go]), &NSArray::new(), UNNotificationCategoryOptions::empty());
        centre().setNotificationCategories(&NSSet::from_retained_slice(&[kind]));
        c.setCategoryIdentifier(&NSString::from_str(KIND));
    }
    let info = NSDictionary::from_slices(&[&*NSString::from_str(TARGET)], &[&*NSString::from_str(target)]);
    // SAFETY: a dictionary of strings, which is one of the kinds allowed.
    unsafe { c.setUserInfo(info.cast_unchecked()) };
    if sound {
        c.setSound(Some(&UNNotificationSound::defaultSound()));
    }
    let r = UNNotificationRequest::requestWithIdentifier_content_trigger(&NSString::from_str(id), &c, None);
    let (tx, rx) = channel();
    let added = RcBlock::new(move |e: *mut NSError| {
        // SAFETY: null, or an error that lives as long as this call.
        let _ = tx.send(unsafe { e.as_ref() }.map(|e| e.localizedDescription().to_string()));
    });
    centre().addNotificationRequest_withCompletionHandler(&r, Some(&added));
    match rx.recv_timeout(PATIENCE) {
        Ok(None) => Ok(()),
        Ok(Some(e)) => Err(e),
        Err(_) => Err("macOS did not answer".into()),
    }
}

fn clear(ids: &[&str]) -> Result<(), String> {
    if ids == ["all"] {
        centre().removeAllDeliveredNotifications();
    } else {
        let ids: Vec<_> = ids.iter().map(|i| NSString::from_str(i)).collect();
        centre().removeDeliveredNotificationsWithIdentifiers(&NSArray::from_retained_slice(&ids));
    }
    // Taking away has no answer of its own. Asking what is left does, and
    // comes after it, so we do not leave before it is done.
    delivered().map(|_| ())
}

/// What a notification carries for its click, empty if it has none.
fn target(c: &UNNotificationContent) -> String {
    let t = c.userInfo().objectForKey(&NSString::from_str(TARGET));
    t.and_then(|t| t.downcast::<NSString>().ok()).map(|t| t.to_string()).unwrap_or_default()
}

fn delivered() -> Result<Vec<String>, String> {
    let (tx, rx) = channel();
    let got = RcBlock::new(move |l: NonNull<NSArray<UNNotification>>| {
        // SAFETY: macOS passes a list that lives as long as this call.
        let l = unsafe { l.as_ref() };
        let line = |n: Retained<UNNotification>| {
            let (r, c) = (n.request(), n.request().content());
            format!("{}\t{}\t{}\t{}", r.identifier(), c.title(), c.body(), target(&c))
        };
        let _ = tx.send(l.iter().map(line).collect());
    });
    centre().getDeliveredNotificationsWithCompletionHandler(&got);
    rx.recv_timeout(PATIENCE).map_err(|_| "macOS did not answer".into())
}

fn list() -> Result<(), String> {
    delivered()?.iter().for_each(|l| println!("{l}"));
    Ok(())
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
    let failed = |e: &str| (0, e.to_string());
    let s = NSAppleScript::initWithSource(NSAppleScript::alloc(), &NSString::from_str(&script)).ok_or(failed("no script"))?;
    let mut e: Option<Retained<NSDictionary<NSString, AnyObject>>> = None;
    // SAFETY: the types are Apple's. By hand, since the binding takes the answer
    // for one that is always there, and after an error it is not.
    let answer: Option<Retained<AnyObject>> = unsafe { msg_send![&*s, executeAndReturnError: &mut e] };
    if answer.is_some() {
        return Ok(());
    }
    let e = e.ok_or(failed("no reason given"))?;
    // SAFETY: two constants of Foundation's; the first is the key of a number.
    let (number, words) = unsafe { (e.objectForKey(NSAppleScriptErrorNumber), e.objectForKey(NSAppleScriptErrorMessage)) };
    let number = number.map_or(0, |n| unsafe { msg_send![&*n, intValue] });
    let words = words.and_then(|w| w.downcast::<NSString>().ok()).map(|w| w.to_string());
    Err((number, words.unwrap_or_else(|| format!("error {number}"))))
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

define_class!(
    // SAFETY: NSObject has no rules for subclasses, and this one has no Drop.
    #[unsafe(super(NSObject))]
    struct Clicks;

    unsafe impl NSObjectProtocol for Clicks {}

    unsafe impl UNUserNotificationCenterDelegate for Clicks {
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn clicked(&self, _: &UNUserNotificationCenter, r: &UNNotificationResponse, done: &DynBlock<dyn Fn()>) {
            CLICKED.store(true, Ordering::Relaxed);
            leave_in(ANSWER);
            let target = NSString::from_str(&target(&r.notification().request().content()));
            // SAFETY: `go` below, which takes a string. Apple does not say which
            // thread this is on, and a script needs the main one.
            let _: () = unsafe { msg_send![self, performSelectorOnMainThread: sel!(go:), withObject: &*target, waitUntilDone: true] };
            done.call(());
            leave_in(Duration::from_millis(500));
        }
    }

    impl Clicks {
        #[unsafe(method(go:))]
        fn go(&self, target: &NSString) {
            click(&target.to_string());
        }
    }
);

/// A click has come: from then on it may take as long as his answer to macOS.
static CLICKED: AtomicBool = AtomicBool::new(false);

fn leave_in(t: Duration) {
    std::thread::spawn(move || {
        std::thread::sleep(t);
        std::process::exit(0);
    });
}

fn wait_for_click() -> Result<(), String> {
    // SAFETY: `init` of NSObject on a class of ours without fields.
    let clicks: Retained<Clicks> = unsafe { msg_send![Clicks::alloc(), init] };
    // Before the event loop starts, or the click that started us is lost.
    centre().setDelegate(Some(ProtocolObject::from_ref(&*clicks)));
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(10));
        if !CLICKED.load(Ordering::Relaxed) {
            std::process::exit(0);
        }
    });
    // SAFETY: on the main thread, as AppKit demands; `run` takes nothing.
    unsafe {
        let app: Retained<AnyObject> = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![&*app, run];
    }
    Ok(())
}
