// What ph setup adds to the end of his .zshrc: the prompt's colours and cdp. The line that
// starts tmux is his to change: ph finds it and says what to put round it.
use super::files::{Change, comment, folder, his, home, ours, read, short, told, with_line, without_line, words};
use super::{Look, State::*};
use crate::client;
use std::fs;

/// Loads the prompt's colours: in a pane of the staging copy those of the staging copy.
/// `||`, not `&&`: as the last line of a .zshrc that would leave a failure
/// behind in every other terminal, and his prompt shows those.
const SOURCE: &str = "[[ -z $PH_PANE ]] || source ${PH_DIR:-$HOME/.ph}/prompt.zsh";
/// The function without `cdp()`: where cdp is an alias, that is a syntax error
/// that ends the .zshrc. The alias would win over the function, so it goes.
const CDP: &str = "unalias cdp 2>/dev/null; function cdp { local d; d=$(ph project) && cd \"$d\"; }";

/// The file zsh reads for every shell he types in.
pub fn rc() -> String {
    format!("{}/.zshrc", folder("ZDOTDIR", home()))
}

/// Whether he has no zsh, so that nothing here is for him.
pub fn none() -> bool {
    !std::env::var("SHELL").unwrap_or_default().ends_with("zsh") && fs::symlink_metadata(rc()).is_err()
}

pub fn colours() -> Result<Look, String> {
    let text = read(&rc())?;
    let last = |is: fn(&str) -> bool| text.lines().enumerate().filter(|l| is(l.1)).last().map(|l| l.0);
    Ok(match (last(sources), last(loads_p10k)) {
        (Some(us), Some(p10k)) if us < p10k => {
            let about = format!("line {} of {} loads the colours before line {} loads powerlevel10k, which sets its own", us + 1, short(&rc()), p10k + 1);
            let without = without_line(&text, SOURCE);
            if without == text {
                return Ok(Look::new(Differs, about + ". That line is your own: move it to the end"));
            }
            Look { changes: his(&rc(), &text, with_line(&without, SOURCE)).into_iter().collect(), ..Look::new(Differs, about) }
        }
        (Some(_), _) => Look::new(Done, told(&rc())),
        _ => match rc_has(sources)? {
            Some(f) => Look::new(Done, told(&f)),
            None => add(SOURCE, Missing, format!("no line in {}", told(&rc())))?,
        },
    })
}

pub fn cdp() -> Result<Look, String> {
    Ok(match (rc_has(|l| l.contains("ph project"))?, rc_has(defines_cdp)?) {
        (Some(f), _) => Look::new(Done, told(&f)),
        (None, Some(f)) => add(CDP, Differs, format!("you have a cdp of your own in {}", told(&f)))?,
        _ => add(CDP, Missing, format!("no cdp in {}", told(&rc())))?,
    })
}

/// To the end of the file, whatever is in it.
fn add(line: &str, state: super::State, about: String) -> Result<Look, String> {
    let text = read(&rc())?;
    Ok(Look { changes: his(&rc(), &text, with_line(&text, line)).into_iter().collect(), ..Look::new(state, about) })
}

pub fn no_colours() -> Result<Vec<Change>, String> {
    without(SOURCE)
}

pub fn no_cdp() -> Result<Vec<Change>, String> {
    without(CDP)
}

fn without(line: &str) -> Result<Vec<Change>, String> {
    let text = read(&rc())?;
    Ok(his(&rc(), &text, without_line(&text, line)).into_iter().collect())
}

/// Which file loads the colours in a line of his own, once ours is out.
pub fn loads_prompt() -> Result<Option<String>, String> {
    rc_has(sources)
}

pub fn tmux() -> Result<Look, String> {
    Ok(match attaches(&read(&rc())?) {
        (false, _) => Look::new(NotApplicable, format!("{} does not attach to tmux", short(&rc()))),
        (true, None) => Look::new(Done, told(&rc())),
        (true, Some((i, l))) => Look::new(Missing, format!("line {} of {} starts tmux in a pane of ph too. Put these lines round it, or round the whole command that it is a part of:\n\n  if [[ -z $PH_PANE ]]; then\n    {}\n  fi", i + 1, told(&rc()), l.trim())),
    })
}

/// Whether a line of a .zshrc sources our colours, however it is written.
fn sources(line: &str) -> bool {
    let prompt = ours("prompt.zsh");
    !comment(line) && words(&line.replace("${PH_DIR:-$HOME/.ph}", &client::dir())).any(|w| w == prompt)
}

/// Whether a line is what loads or configures powerlevel10k, which sets its
/// colours afresh.
fn loads_p10k(line: &str) -> bool {
    !comment(line) && (line.contains("p10k.zsh") || line.contains("powerlevel10k")) && !line.contains("instant-prompt")
}

/// Which file has a line like this: his .zshrc, or one that it names (his
/// aliases, say).
fn rc_has(is: impl Fn(&str) -> bool) -> Result<Option<String>, String> {
    let text = read(&rc())?;
    let small = |f: &String| f.starts_with('/') && fs::metadata(f).is_ok_and(|m| m.is_file() && m.len() < 256 << 10);
    let named: Vec<String> = text.lines().filter(|l| !comment(l) && !sources(l)).flat_map(words).filter(small).collect();
    let has = |t: &str| t.lines().any(|l| !comment(l) && is(l));
    if has(&text) {
        return Ok(Some(rc()));
    }
    Ok(named.into_iter().find(|f| fs::read_to_string(f).is_ok_and(|t| has(&t))))
}

fn defines_cdp(line: &str) -> bool {
    let l = line.trim_start();
    ["cdp()", "cdp ()", "function cdp", "alias cdp="].iter().any(|d| l.starts_with(d))
}

/// Where a command in this line starts or attaches to tmux.
fn starts_tmux(line: &str) -> Option<usize> {
    line.match_indices("tmux").map(|m| m.0).find(|&i| {
        let (before, after) = (&line[..i], &line[i + 4..]);
        let next = after.split_whitespace().find(|w| !w.starts_with('-')).unwrap_or("");
        let word = !before.ends_with(|c: char| c.is_alphanumeric() || "_-.$~{[".contains(c)) && (after.is_empty() || after.starts_with([' ', ';']));
        let asked = ["-v", "which", "type", "man"].iter().any(|w| before.trim_end().ends_with(w));
        word && !asked && (matches!(next.trim_end_matches(';'), "" | "a" | "at" | "attach" | "attach-session" | "new" | "new-session") || matches!(next, "||" | "&&" | "}"))
    })
}

/// Whether the .zshrc starts tmux by itself, and the first line that does so in a pane of ph
/// too, by its number from 0. What he does by hand, in an alias or a function, is not that.
fn attaches(text: &str) -> (bool, Option<(usize, String)>) {
    let (mut found, mut inside, mut guarded) = (false, false, 0);
    for (i, l) in text.lines().enumerate().filter(|(_, l)| !comment(l)) {
        let word = l.trim_start();
        let function = l.contains("()") || word.starts_with("function ");
        if inside || function {
            inside = if inside { !l.starts_with('}') } else { l.trim_end().ends_with('{') };
            continue;
        }
        // An `if` that tests PH_PANE, to its `fi`.
        let opens = word.starts_with("if ") && !l.trim_end().ends_with("fi");
        guarded += (opens && (guarded > 0 || l.contains("PH_PANE"))) as usize;
        if !word.starts_with("alias ") && starts_tmux(l).is_some() {
            found = true;
            if guarded == 0 && !l.contains("PH_PANE") {
                return (true, Some((i, l.into())));
            }
        }
        guarded -= (guarded > 0 && word.split([' ', ';']).next() == Some("fi")) as usize;
    }
    (found, None)
}
