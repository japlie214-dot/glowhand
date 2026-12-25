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
