// The shader's files and the line in his Ghostty config that has Ghostty load them.
use super::files::{Change, folder, his, home, ours, read, short, told, with_line, without_line};
use super::{Look, State::*, files_of_ours};
use crate::{client, fx};
use std::fs;

/// The shader's two files and the one that loads them.
pub fn shader() -> Look {
    let conf = ours("ghostty.conf");
    let want: Vec<(String, String)> = our_shaders().into_iter().chain([(conf.clone(), conf_text())]).collect();
    let old = shaders().into_iter().filter(|f| want.iter().all(|w| w.0 != *f)).collect();
    files_of_ours(&conf, want, old)
}

pub fn no_shader() -> Vec<Change> {
    shaders().into_iter().chain([ours("ghostty.conf"), ours("ghostty.told")]).map(Change::Delete).collect()
}

/// The line in his config, at the end of the last one that Ghostty reads.
pub fn line() -> Result<Look, String> {
    let by_hand = |e| format!("{e}\nAdd this line to your Ghostty config yourself:\n\n  {}", config_line());
    if let Some(f) = loaded_by(&ours("ghostty.conf")).map_err(by_hand)? {
        return Ok(Look::new(Done, told(&f)));
    }
    let file = config();
    let text = read(&file).map_err(by_hand)?;
    Ok(Look { changes: his(&file, &text, with_line(&text, &config_line())).into_iter().collect(), ..Look::new(Missing, format!("no line in {}", told(&file))) })
}

/// What there is to say of the place of the line.
pub fn note() -> &'static str {
    if configs().1.len() > 1 { "Ghostty reads more than one config file; this is the last it reads.\n" } else { "" }
}

/// The line out again, and what is left to him.
pub fn no_line() -> Result<(Vec<Change>, String), String> {
    let (mut all, mut left) = (Vec::new(), String::new());
    for f in configs().1 {
        let text = read(&f)?;
        let new = without_line(&text, &config_line());
        if new.lines().any(|l| loads(l, &ours("ghostty.conf"))) {
            left += &format!("{} still loads {}, in a line of your own: take that out too\n", told(&f), short(&ours("ghostty.conf")));
        }
        all.extend(his(&f, &text, new));
    }
    Ok((all, left))
}

/// The config files Ghostty reads, in its order (`loadDefaultFiles` in its
/// Config.zig, 1.4.0). It skips one that is missing or empty.
pub fn all_configs() -> [String; 4] {
    let home = home();
    let xdg = folder("XDG_CONFIG_HOME", format!("{home}/.config"));
    let first = format!("{xdg}/ghostty/config");
    let app = format!("{home}/Library/Application Support/com.mitchellh.ghostty/config");
    [first.clone(), format!("{first}.ghostty"), app.clone(), format!("{app}.ghostty")]
}

/// The first of them, and those that are there.
fn configs() -> (String, Vec<String>) {
    let all = all_configs();
    (all[0].clone(), all.into_iter().filter(|p| fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() > 0)).collect())
}

/// Where our line goes: the last file that Ghostty reads.
fn config() -> String {
    let (first, files) = configs();
    files.last().cloned().unwrap_or(first)
}

/// Whether a line of a config loads our file, however it is written.
fn loads(line: &str, conf: &str) -> bool {
    let Some((key, value)) = line.split_once('=') else { return false };
    let value = value.trim().trim_matches('"');
    let value = value.strip_prefix('?').unwrap_or(value).trim_matches('"');
    key.trim() == "config-file" && (value == conf || value == short(conf))
}

/// The config that loads our file already, if one does.
pub fn loaded_by(conf: &str) -> Result<Option<String>, String> {
    for f in configs().1 {
        if read(&f)?.lines().any(|l| loads(l, conf)) {
            return Ok(Some(f));
        }
    }
    Ok(None)
}

fn config_line() -> String {
    format!("config-file = ?{}", short(&ours("ghostty.conf")))
}

/// The shaders in our folder that ph wrote, now or in an older version.
fn shaders() -> Vec<String> {
    let dir = client::dir();
    let ours = |n: &str| n == "phactory.glsl" || n.strip_prefix("phactory-").and_then(|n| n.strip_suffix(".glsl")).map(|n| n.strip_suffix("-bars").unwrap_or(n)).is_some_and(|id| id.len() == 8 && id.bytes().all(|b| b.is_ascii_hexdigit()));
    let mut found: Vec<String> = fs::read_dir(&dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| ours(n)).map(|n| format!("{dir}/{n}")).collect();
    found.sort();
    found
}

/// Those of this build, where they go and what is in them.
fn our_shaders() -> [(String, String); 2] {
    fx::shaders().map(|(name, text)| (ours(&name), text))
}

/// Ghostty takes these two for tabs of its own, also while it has only one. Taking that
/// away (`unbind`) is not enough: a key that is nothing to Ghostty goes on to AppKit, whose
/// windows with tabs keep these two for themselves, and no program sees them. So they are
/// bound, to what every key does anyway, and `unconsumed` has Ghostty send the key as well.
/// Not `ignore`, which sends nothing.
const TAB_KEYS: &str = "keybind = unconsumed:ctrl+tab=scroll_to_bottom\nkeybind = unconsumed:ctrl+shift+tab=scroll_to_bottom\n";

pub const TAB_NOTE: &str = "It gives ctrl+tab and ctrl+shift+tab to ph, for its tabs. For Ghostty's own cmd+shift+] and cmd+shift+[ stay.";

/// The file that loads the shader. PH_SHADER comes with it into every window
/// that has it: by that a client knows (client.rs), and by its value, which
/// one. The same value is in the shader's name: Ghostty means to load its
/// shaders again on a reload only when their names changed. 1.4 loads them
/// always, because it compares where the names are in memory, and we should not
/// depend on that.
///
/// Ours needs no animation loop: the daemon's numbers ask for a picture whenever
/// something moves. With the loop, which Ghostty has on by default for any
/// shader, the window in front is drawn anew every 8 ms for nothing. A shader
/// of his own may need it, and what he wrote about it himself stays.
fn conf_text() -> String {
    let head = "# Written by `ph setup`, and written over by the next one.\n";
    // The staging window takes his own shaders back, so there it is always off.
    let still = if !client::staging() && configs().1.iter().any(|f| has_shaders(f, 0)) { "" } else { "custom-shader-animation = false\n" };
    let shaders = our_shaders().map(|s| format!("custom-shader = {}\n", s.0)).concat();
    let ours = format!("{shaders}{still}{TAB_KEYS}env = PH_SHADER={}\n", fx::shader_id());
    if !client::staging() {
        return format!("{head}{ours}");
    }
    // The Ghostty that `ph --dev` opens reads his config and then this. Its
    // command is the staging copy and no shell, so his .zshrc, which may attach to the
    // real ph, does not run. It must not bring back his windows, or save over them.
    let exe = std::env::current_exe().unwrap_or_default();
    format!(
        "{head}# Only for the window of `ph --dev`, after your own config: an empty value takes back what that set.\ncustom-shader =\n{ours}env = PH_DIR={}\ninitial-command =\ncommand = direct:{} attach\nwindow-save-state = never\nquit-after-last-window-closed = true\n",
        client::dir(),
        exe.display()
    )
}

/// Whether a Ghostty config, or one that it loads, has shaders of his own or
/// says when they are drawn. Ours is not one of them.
fn has_shaders(file: &str, deep: u8) -> bool {
    let dir = file.rsplit_once('/').map_or("", |f| f.0);
    fs::read_to_string(file).unwrap_or_default().lines().filter_map(|l| l.split_once('=')).any(|(key, value)| {
        let value = value.trim().trim_matches('"').trim_start_matches('?').trim_matches('"');
        match key.trim() {
            "custom-shader" | "custom-shader-animation" => !value.is_empty(),
            "config-file" if deep < 4 && value != ours("ghostty.conf") && value != short(&ours("ghostty.conf")) => {
                let path = value.strip_prefix("~/").map_or_else(|| if value.starts_with('/') { value.into() } else { format!("{dir}/{value}") }, |r| format!("{}/{r}", home()));
                has_shaders(&path, deep + 1)
            }
            _ => false,
        }
    })
}
