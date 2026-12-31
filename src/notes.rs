// What he wrote on a page of `ph view`, as a file that is a signal too: it is not there
// while the page is open, and it is there once that is closed, however it was. Meanwhile
// the editor keeps a draft of the same name in the folder `open` beside it, whole at every
// letter, and the daemon ends that and moves it (`Core::end_notes`). Not here: what a note
// looks like, which is the editor's.
use std::ffi::OsString;
use std::fs;
use std::io::{ErrorKind, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// All there is in the file if he closed the page and wrote nothing. Agents look for
/// this very line.
const NONE: &str = "no notes";
/// Begins the last line if it was not he who closed the page.
const EARLY: &str = "closed early: ";
/// How long an answer is kept: long enough for an agent that is resumed weeks later.
const KEPT: Duration = Duration::from_secs(30 * 24 * 3600);

/// So many earlier comments a page shows at most.
const SENT: usize = 200;

/// The file that the editor keeps.
pub fn draft(file: &Path) -> PathBuf {
    file.with_file_name("open").join(file.file_name().unwrap_or_default())
}

/// Where the changes stand that a page of `ph view --diff` shows. It goes with the page.
pub fn diff(file: &Path) -> PathBuf {
    file.with_file_name("diff").join(file.file_name().unwrap_or_default()).with_extension("diff")
}

/// Whose the comments are, for as long as that session has not had them.
pub fn owed(file: &Path) -> PathBuf {
    file.with_file_name("owed").join(file.file_name().unwrap_or_default()).with_extension("json")
}

/// All that is owed after a stop of ph, each with the file of its comments. Without that file nothing was opened.
pub fn left_owed(dir: &str) -> Vec<(PathBuf, Vec<u8>)> {
    let dir = Path::new(dir).join("notes");
    let all = fs::read_dir(dir.join("owed")).into_iter().flatten().flatten().map(|e| (dir.join(e.file_name()).with_extension("txt"), e.path()));
    all.filter(|(file, owed)| file.exists() || draft(file).exists() || fs::remove_file(owed).is_err()).filter_map(|(file, owed)| Some((file, fs::read(owed).ok()?))).collect()
}

/// What begins a comment, `plan.md:12: `: the page, and then the line and his words. The lines that ph writes have none.
fn begins(line: &str) -> Option<(&str, &str)> {
    let is = |i: usize| line[i + 1..].split_once(": ").is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    line.match_indices(':').find(|(i, _)| is(*i)).map(|(i, _)| (&line[..i], &line[i + 1..]))
}

/// The comments in a file, each with all its lines.
pub fn each(text: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for l in text.split_inclusive('\n') {
        match all.last_mut() {
            Some(c) if l.starts_with(char::is_whitespace) => c.push_str(l),
            _ => all.push(l.into()),
        }
    }
    all
}

/// The comments that the page shows as sent, which the editor only reads.
pub fn sent(file: &Path) -> PathBuf {
    file.with_file_name("sent").join(file.file_name().unwrap_or_default())
}

/// The folder in which the pages of an answer have the names that stand in it. It is there for as long as the answer.
fn of(file: &Path) -> PathBuf {
    file.with_file_name("of").join(file.file_name().unwrap_or_default())
}

/// A page opens in this folder, and `file` is to have the comments on it. What he said of that very page before, whoever had
/// opened it then, goes into `sent`, the newest `SENT`: he sees it again and nobody gets it twice.
pub fn remember(file: &Path, page: &Path) -> std::io::Result<()> {
    let folder = std::env::current_dir()?;
    let Ok(page) = std::path::absolute(page) else { return Ok(()) };
    fs::write(of(file), folder.as_os_str().as_bytes())?;
    let Ok(is) = page.canonicalize() else { return Ok(()) }; // a new file has none
    let Some(dir) = file.parent() else { return Ok(()) };
    let mut before: Vec<(SystemTime, PathBuf)> = fs::read_dir(dir)?.flatten().filter_map(|e| Some((e.metadata().ok().filter(|m| m.is_file())?.modified().ok()?, e.path()))).collect();
    before.sort();
    let mut all: Vec<String> = Vec::new();
    for (_, old) in before {
        let Ok(folder) = fs::read(of(&old)) else { continue };
        let folder = PathBuf::from(OsString::from_vec(folder));
        let text = fs::read_to_string(&old).unwrap_or_default();
        // As the editor finds it, by the whole path: a page behind a link may have the same name.
        all.extend(each(&text).iter().filter_map(|c| {
            let (name, rest) = begins(c)?;
            folder.join(name).canonicalize().is_ok_and(|p| p == is).then(|| format!("{}:{rest}", page.display()))
        }));
    }
    fs::write(sent(file), all[all.len().saturating_sub(SENT)..].concat())
}

/// Whether he had not ended the comment that this line begins.
pub fn unfinished(line: &str) -> bool {
    begins(line).is_some_and(|b| b.1.split_once(": ").is_some_and(|l| l.1.starts_with("(unfinished) ")))
}

/// How many comments are in an answer, how many that he had not ended, and why it was closed early, or nothing. A file that
/// cannot be read is an error: it says nothing of how many there are.
pub fn count(file: &Path) -> std::io::Result<(usize, usize, String)> {
    let text = String::from_utf8_lossy(&fs::read(file)?).into_owned();
    let (open, done): (Vec<&str>, Vec<&str>) = text.lines().filter(|l| !l.starts_with(' ') && begins(l).is_some()).partition(|l| unfinished(l));
    Ok((done.len(), open.len(), text.lines().last().and_then(|l| l.strip_prefix(EARLY)).unwrap_or("").into()))
}

/// A name for the answer about `of` that no other opening has or had: `plan-1.txt`.
/// Its draft is made at once, which takes the name.
pub fn begin(dir: &str, of: &str) -> Result<PathBuf, String> {
    let dir = std::path::absolute(dir).map_err(|e| e.to_string())?.join("notes");
    ["open", "diff", "sent", "of", "owed"].iter().try_for_each(|d| fs::create_dir_all(dir.join(d))).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    // It goes into commands, so nothing that needs quotes.
    let stem = Path::new(of).file_stem().unwrap_or_default().to_string_lossy();
    let stem: String = stem.chars().take(40).map(|c| if c.is_alphanumeric() || c == '_' || c == '.' { c } else { '-' }).collect();
    let stem = stem.trim_start_matches(['-', '.']);
    let mut n = 0;
    loop {
        n += 1;
        let file = dir.join(format!("{}-{n}.txt", if stem.is_empty() { "page" } else { stem }));
        match fs::File::create_new(draft(&file)) {
            Ok(_) if file.exists() => _ = fs::remove_file(draft(&file)),
            Ok(_) => return Ok(file),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("cannot make {}: {e}", draft(&file).display())),
        }
    }
}

/// Nothing was opened, so there will be no answer.
pub fn forget(file: &Path) {
    let _ = fs::remove_file(draft(file));
    [diff(file), sent(file), of(file)].iter().for_each(|f| _ = fs::remove_file(f));
}

/// The page is closed: by him, or `early`, for a reason that is said. The file comes
/// by a rename, so nobody reads half of it. If that fails the draft has all that he wrote, and this can be tried again.
pub fn end(file: &Path, early: Option<&str>) -> std::io::Result<()> {
    let from = draft(file);
    let text = fs::read(&from)?;
    [diff(file), sent(file)].iter().for_each(|f| _ = fs::remove_file(f));
    // The try before this one may have got as far as its last line.
    let ended = String::from_utf8_lossy(&text).lines().last().is_some_and(|l| l == NONE || l.starts_with(EARLY));
    let line = match early {
        _ if ended => String::new(),
        Some(why) => format!("{EARLY}{why}\n"),
        None if text.is_empty() => format!("{NONE}\n"),
        None => String::new(),
    };
    if !line.is_empty() {
        fs::File::options().append(true).open(&from)?.write_all(line.as_bytes())?;
    }
    fs::rename(&from, file)
}

/// Whether he had closed the page himself, and only its file could not be written.
fn he_closed(file: &Path) -> bool {
    fs::read(owed(file)).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).is_some_and(|o| o["closed"] == true)
}

/// The pages that were open when the last daemon died: nobody else ends them.
pub fn end_left(dir: &str) {
    let dir = Path::new(dir).join("notes");
    for e in fs::read_dir(dir.join("open")).into_iter().flatten().flatten() {
        let file = dir.join(e.file_name());
        // One that wrote once more after the end: the answer was given. And what a killed editor left of a save.
        if file.exists() || e.file_name().to_string_lossy().starts_with('.') {
            forget(&file);
        } else if let Err(e) = end(&file, Some("ph stopped").filter(|_| !he_closed(&file))) {
            eprintln!("ph: cannot write {}: {e}", file.display());
        }
    }
}

/// Delete the answers that are older than `KEPT`.
pub fn sweep(dir: &str) {
    for e in fs::read_dir(Path::new(dir).join("notes")).into_iter().flatten().flatten() {
        let old = e.metadata().is_ok_and(|m| m.is_file() && m.modified().is_ok_and(|t| t.elapsed().is_ok_and(|a| a > KEPT)));
        if old {
            let _ = fs::remove_file(e.path());
            let _ = fs::remove_file(of(&e.path()));
        }
    }
}
