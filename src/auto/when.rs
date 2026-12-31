// When an automation is due: reading a schedule, saying it in words, and the
// times it falls on, all in local time. Not here: which of them were missed
// (core/auto.rs).
//
// Our own, because it is one page: a crate for cron brings one for dates too,
// and neither says "weekly sat 09:00".

const DAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];

/// A schedule as the five fields of cron, each a set of bits. The words
/// (`hourly`, `daily`, `weekly`) are short for one.
pub struct When {
    minute: u64,
    hour: u64,
    day: u64,
    month: u64,
    weekday: u64,
    /// Both fields of days are set: then either is enough, as in cron.
    either: bool,
    says: String,
}

impl When {
    pub fn new(typed: &str) -> Result<When, String> {
        let words: Vec<String> = typed.split_whitespace().map(str::to_lowercase).collect();
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let (cron, says) = match words[..] {
            ["hourly"] => ("0 * * * *".into(), "every hour, on the hour".into()),
            ["daily", t] => {
                let (h, m) = clock(t)?;
                (format!("{m} {h} * * *"), format!("every day at {h:02}:{m:02}"))
            }
            ["weekly", d, t] => {
                let ((h, m), d) = (clock(t)?, day(d).ok_or(format!("{d:?} is no day of the week; say for example weekly sat 09:00"))?);
                (format!("{m} {h} * * {d}"), format!("every {} at {h:02}:{m:02}", DAYS[d as usize]))
            }
            [_, _, _, _, _] => (words.join(" "), format!("cron {}", words.join(" "))),
            _ => return Err(format!("cannot read the schedule {typed:?}; say hourly, daily 07:00, weekly sat 09:00, or five fields of cron like \"0 9 * * 1-5\"")),
        };
        let f: Vec<&str> = cron.split(' ').collect();
        let mut weekday = field(f[4], 0, 7, "day of the week")?;
        weekday |= weekday >> 7 & 1; // 7 is Sunday too
        let w = When {
            minute: field(f[0], 0, 59, "minute")?,
            hour: field(f[1], 0, 23, "hour")?,
            day: field(f[2], 1, 31, "day of the month")?,
            month: field(f[3], 1, 12, "month")?,
            weekday,
            either: !f[2].starts_with('*') && !f[4].starts_with('*'),
            says,
        };
        w.next(super::now()).map(|_| ()).ok_or(format!("the schedule {typed:?} never comes"))?;
        Ok(w)
    }

    /// In words, with the next time, so that a wrong one is seen at once. Of
    /// cron's fields nobody is sure, so of those three times.
    pub fn preview(&self, after: i64) -> String {
        let mut t = after;
        let mut next = std::iter::from_fn(|| self.next(t).inspect(|n| t = *n)).map(|n| super::stamp(n, c"%Y-%m-%d %H:%M"));
        let first = next.next().unwrap_or_default();
        let more: Vec<String> = next.take(if self.says.starts_with("cron") { 2 } else { 0 }).collect();
        format!("{}, next {first}{}", self.says, if more.is_empty() { String::new() } else { format!(", then {}", more.join(" and ")) })
    }

    pub fn says(&self) -> &str {
        &self.says
    }

    /// The first time after `after`. None if there is none in the next nine
    /// years: 29 February can be eight away.
    pub fn next(&self, after: i64) -> Option<i64> {
        let from = super::local(after);
        let begin = from.tm_hour * 60 + from.tm_min;
        for ahead in 0..9 * 366 {
            // Noon is there on every day, also when the clock is changed.
            let d = super::local(at(from.tm_year, from.tm_mon, from.tm_mday + ahead, 12, 0));
            let has = |set: u64, n: i32| set >> n & 1 == 1;
            let (day, weekday) = (has(self.day, d.tm_mday), has(self.weekday, d.tm_wday));
            if !has(self.month, d.tm_mon + 1) || !(if self.either { day || weekday } else { day && weekday }) {
                continue;
            }
            let minutes = (if ahead == 0 { begin } else { 0 })..24 * 60;
            let hit = minutes.filter(|n| has(self.hour, n / 60) && has(self.minute, n % 60)).map(|n| at(d.tm_year, d.tm_mon, d.tm_mday, n / 60, n % 60)).find(|t| *t > after);
            if hit.is_some() {
                return hit;
            }
        }
        None
    }

    /// Every time after `after` up to `now`: the last thousand, for something
    /// that is due each minute on a Mac that was off for a month.
    pub fn between(&self, after: i64, now: i64) -> Vec<i64> {
        let mut t = after;
        let mut all: Vec<i64> = std::iter::from_fn(|| self.next(t).filter(|n| *n <= now).inspect(|n| t = *n)).collect();
        all.drain(..all.len().saturating_sub(1000));
        all
    }
}

/// `09:00` as an hour and a minute.
fn clock(s: &str) -> Result<(u32, u32), String> {
    let t = s.split_once(':').filter(|(_, m)| m.len() == 2).and_then(|(h, m)| Some((h.parse().ok()?, m.parse().ok()?)));
    t.filter(|(h, m)| *h < 24 && *m < 60).ok_or(format!("{s:?} is no time of the day; say for example 09:00"))
}

fn day(s: &str) -> Option<u32> {
    DAYS.iter().position(|d| s.len() >= 3 && d.to_lowercase().starts_with(s)).map(|d| d as u32)
}

/// One field of cron: `*`, `5`, `1-5`, `*/15`, `1,3`, and for days their names.
fn field(s: &str, lo: u32, hi: u32, what: &str) -> Result<u64, String> {
    let wrong = || format!("cannot read {s:?} as the {what} ({lo} to {hi}) of a cron schedule");
    let num = |w: &str| w.parse().ok().or(day(w).filter(|_| hi == 7)).filter(|n| (lo..=hi).contains(n)).ok_or_else(wrong);
    let mut set = 0;
    for part in s.split(',') {
        let (range, step) = part.split_once('/').map_or((part, None), |(r, n)| (r, Some(n)));
        let (from, to) = match range.split_once('-') {
            _ if range == "*" => (lo, hi),
            Some((a, b)) => (num(a)?, num(b)?),
            None => (num(range)?, if step.is_some() { hi } else { num(range)? }),
        };
        let step = step.map_or(Ok(1), |n| n.parse().ok().filter(|n| *n > 0).ok_or_else(wrong))?;
        if from > to {
            return Err(wrong());
        }
        (from..=to).step_by(step).for_each(|n| set |= 1u64 << n);
    }
    Ok(set)
}

/// The time of a date here, in seconds since 1970. A time that the change of the
/// clock leaves out becomes the one an hour on, so nothing is skipped by it.
pub(super) fn at(year: i32, month: i32, day: i32, hour: i32, minute: i32) -> i64 {
    // SAFETY: tm is plain data; mktime reads it and puts it in order.
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        (tm.tm_year, tm.tm_mon, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_isdst) = (year, month, day, hour, minute, -1);
        libc::mktime(&mut tm)
    }
}
