// What speaks to macOS: posting, asking, taking away, and the click that starts us.
use super::{PATIENCE, REFUSED, click, extra};
use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AllocAnyThread, class, define_class, msg_send, sel};
use objc2_foundation::{NSAppleScript, NSAppleScriptErrorMessage, NSAppleScriptErrorNumber, NSArray, NSBundle, NSDictionary, NSError, NSSet, NSString};
use objc2_user_notifications::*;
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
/// How long the owner has to answer the question for permission.
const ANSWER: Duration = Duration::from_secs(120);

pub fn run(a: &[&str]) -> Result<(), String> {
    match *a {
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
    }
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

/// Run a line of AppleScript. The error is its number and what it says.
pub fn run_script(script: &str) -> Result<(), (i32, String)> {
    let failed = |e: &str| (0, e.to_string());
    let s = NSAppleScript::initWithSource(NSAppleScript::alloc(), &NSString::from_str(script)).ok_or(failed("no script"))?;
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
