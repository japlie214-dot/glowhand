//! Every failure says what happened, what was found, and what to do next.
use std::fmt;

#[cfg_attr(test, derive(Debug))]
pub struct Fail {
    pub code: &'static str,
    pub what: String,
    pub found: Vec<String>,
    pub next: Vec<String>,
    pub exit: i32,
}

impl Fail {
    pub fn new(code: &'static str, what: impl Into<String>) -> Fail {
        Fail { code, what: what.into(), found: vec![], next: vec![], exit: 1 }
    }
    pub fn found(mut self, s: impl Into<String>) -> Fail { self.found.push(s.into()); self }
    pub fn next(mut self, s: impl Into<String>) -> Fail { self.next.push(s.into()); self }
}

pub const HEARD: &str = "Heard you";
impl Fail {
    /// The same for the person who looks on: what is in the way, in a few plain words.
    pub fn plainly(&self) -> String {
        let quoted = || self.found.iter().chain([&self.what]).filter_map(|t| t.split('"').nth(1)).find(|t| !t.trim().is_empty()).map(|t| format!(" “{}”", crate::brief::name(t, 40))).unwrap_or_default();
        if let Some(d) = self.found.iter().find(|f| f.starts_with(crate::aim::DIALOG)) { return d.split('"').nth(1).filter(|t| !t.trim().is_empty()).map_or("Something came in between".into(), |t| format!("“{}” came in between", crate::brief::name(t, 40))) }
        match self.code {
            "KEYBOARD_TAKEN" | "KEYBOARD_TAKEN_MIDSEND" => format!("Another window{} wants an answer first", quoted()),
            "DIALOG_IN_FRONT" => format!("A dialog{} is in the way", quoted()),
            "COVERED" | "FOCUS_FAILED" | "FOCUS_LOST_MIDSEND" => format!("Another window{} is in the way", quoted()),
            "CONTROL_NOT_FOUND" | "WINDOW_NOT_FOUND" | "NO_SUCH_WINDOW" | "WORDS_NOT_FOUND" | "NOT_SEEN" | "WINDOW_GONE" => "That is not here; looking again".into(),
            "AMBIGUOUS_CONTROL" | "AMBIGUOUS_TITLE" | "AMBIGUOUS_WORDS" | "AMBIGUOUS_APP" => "There are several of these; looking closer".into(),
            "WAIT_TIMEOUT" => "That took too long; looking what is there".into(),
            "PASSWORD_FIELD" | "PASSWORD_PROMPT" | "SECRET_FIELD" | "CARD_FIELD" => "This is for a password or a card number: yours to type".into(),
            "REFUSED" => "This is yours to decide".into(),
            "THEY_SPOKE" => format!("{HEARD}; thinking again"),
            "DECLINED" => "You said no; this is not done".into(),
            "NO_ANSWER" => "No answer; this is not done".into(),
            "CHANGED_MEANWHILE" | "PICTURE_OUTDATED" | "STALE_INDEX" | "CONTROL_MOVING" => "This looks different now; looking again".into(),
            "INTERRUPTED_MIDSEND" | "KEYS_INTERRUPTED" | "FIELD_CHANGED" | "FIELD_CHANGED_MIDSEND" | "PLACE_LOST" => "Something changed here; looking before going on".into(),
            _ => "That did not work; looking for another way".into(),
        }
    }
}

impl Fail {
    /// The command was worded wrongly and nothing was tried: that is no news for the person.
    pub fn is_slip(&self) -> bool { ["UNKNOWN_", "MISSING_", "BAD_", "OPTIONS_", "NO_TARGET", "NOT_A_NUMBER"].iter().any(|p| self.code.starts_with(p)) }
}

impl fmt::Display for Fail {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "ERROR {}: {}", self.code, self.what)?;
        if !self.found.is_empty() {
            writeln!(f, "Diagnosis:")?;
            for s in &self.found { writeln!(f, "  - {s}")?; }
        }
        if !self.next.is_empty() {
            writeln!(f, "Next step:")?;
            for s in &self.next { writeln!(f, "  - {s}")?; }
        }
        Ok(())
    }
}

pub type R<T> = Result<T, Fail>;

/// Errors from the X server connection share one diagnosis.
pub fn x<T, E: fmt::Display>(r: Result<T, E>, doing: &str) -> R<T> {
    r.map_err(|e| {
        let mut f = Fail::new("X11_REQUEST_FAILED", format!("the X server rejected or dropped a request while {doing}"))
            .found(format!("X error: {e}"));
        if e.to_string().contains("Window") || e.to_string().contains("Drawable") {
            f = f.found("the target window probably closed while the command was running")
                .next("run `windows` again and use a current --id");
        } else {
            f = f.next("run `doctor`; if it fails too, the graphical session is gone or restarting");
        }
        f
    })
}
