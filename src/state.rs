// The state of a session: what its agent reports, and what ph makes of that. Here is what all of ph
// has to agree on: the words, which state comes first, which one is news, and the numbers of the shader.
// Not here: how a state looks (draw.rs), and which one a pane shows (core/children.rs, core/render.rs).
use serde::{Deserialize, Serialize};

/// The six states of ADR-003 and `None`, a shell at its prompt. The most urgent is first: a tab has the
/// first of those that its panes have. The place is also in the number of a logo (marks.rs).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Blocked,
    Error,
    Done,
    Working,
    Unknown,
    Idle,
    #[default]
    None,
}

/// Those that a program can be in, for a message that says which there are.
pub const WORDS: &str = "working, blocked, done, idle, error, unknown";

impl State {
    pub const ALL: [State; 7] = [State::Blocked, State::Error, State::Done, State::Working, State::Unknown, State::Idle, State::None];

    pub fn word(self) -> &'static str {
        match self {
            State::Blocked => "blocked",
            State::Error => "error",
            State::Done => "done",
            State::Working => "working",
            State::Unknown => "unknown",
            State::Idle => "idle",
            State::None => "none",
        }
    }

    pub fn of(word: &str) -> Option<State> {
        State::ALL.into_iter().find(|s| s.word() == word)
    }

    /// Whether the owner is to see it from the side: it has a colour of its own on a tab and round a pane.
    pub fn news(self) -> bool {
        matches!(self, State::Blocked | State::Error | State::Done)
    }

    /// Its number in the shader (docs/protocol.md section 10).
    pub fn number(self) -> u32 {
        match self {
            State::None => 0,
            State::Idle => 1,
            State::Working => 2,
            State::Blocked => 3,
            State::Done => 4,
            State::Error => 5,
            State::Unknown => 6,
        }
    }
}

impl std::fmt::Display for State {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.pad(self.word())
    }
}
