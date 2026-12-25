//! Long names and texts are shown in part, and always with a … where something is left out. What is shown of a name can be given
//! back as it stands, and `--full` shows everything. Searching always goes through the whole of it, never only what is shown.
use std::sync::atomic::{AtomicBool, Ordering};

static FULL: AtomicBool = AtomicBool::new(false);
static CUT: AtomicBool = AtomicBool::new(false);
pub fn whole_wanted() -> bool { FULL.load(Ordering::Relaxed) }
pub fn full(on: bool) { FULL.store(on, Ordering::Relaxed) }
/// Whether anything was left out since this was last asked.
pub fn was_cut() -> bool { CUT.swap(false, Ordering::Relaxed) }

fn whole(t: &str, most: usize) -> bool { whole_wanted() || t.chars().count() <= most }

/// A name, without its middle when it is long: names that begin alike often differ at the end.
pub fn name(t: &str, most: usize) -> String {
    if whole(t, most) { return t.to_string() }
    CUT.store(true, Ordering::Relaxed);
    let (all, end) = (t.chars().count(), most / 3);
    let start: String = t.chars().take(most - end - 1).collect();
    format!("{}…{}", start.trim_end(), t.chars().skip(all - end).collect::<String>().trim_start())
}

/// The start of a text, or the place in it where the words are that were looked for (in small letters).
pub fn text(t: &str, most: usize, want: Option<&str>) -> String {
    if whole(t, most) { return t.to_string() }
    CUT.store(true, Ordering::Relaxed);
    let low: Vec<char> = t.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect();
    let words: Vec<char> = want.unwrap_or_default().chars().collect();
    let at = if words.is_empty() { None } else { low.windows(words.len()).position(|w| w == words) };
    let from = at.filter(|a| a + words.len() > most).map_or(0, |a| a.saturating_sub(most.saturating_sub(words.len()) / 2));
    let part: String = t.chars().skip(from).take(most).collect();
    format!("{}{part}{}", if from > 0 { "…" } else { "" }, if from + most < low.len() { "…" } else { "" })
}

/// Whether a name was given as it is shown, with its middle or its end left out.
pub fn is_part(asked: &str) -> bool { asked.split_once('…').is_some_and(|(start, _)| start.trim().chars().count() >= 8) }
/// Whether this is the name that was given in part.
pub fn means(asked: &str, name: &str) -> bool {
    let bare = |t: &str| t.replace('\u{fffc}', " ").split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let (asked, name) = (bare(asked), bare(name));
    asked.split_once('…').is_some_and(|(start, end)| name.len() >= start.len() + end.len() && name.starts_with(start.trim_end()) && name.ends_with(end.trim_start()))
}

/// The first of a list, and how many more there are.
pub fn list(all: &[String], most: usize, between: &str) -> String {
    let more = if all.len() > most { format!("{between}and {} more", all.len() - most) } else { String::new() };
    format!("{}{more}", all[..all.len().min(most)].join(between))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_shown_of_a_name_finds_it_again() {
        let long = "Report about the ducks of the northern lakes and what they eat in the winter months, first part";
        for t in [long, &long.replace(' ', "\n"), &"日本語の長い名前".repeat(20), &format!("{long}: {long}")] { for most in [50, 60, 80] {
            let shown = name(t, most);
            assert!(shown.chars().count() <= most && shown.contains('…') && is_part(&shown) && means(&shown, t), "{shown}");
            assert!(!means(&shown, &t.replace(t.chars().next().unwrap(), "x")));
        } }
        assert!(!means(&name(long, 50), &long.replace("first", "other")));
        assert_eq!(name("Save", 50), "Save");
        // a menu item that is called so is no name in part, and neither is a name without a …
        assert!(!is_part("Save As…") && !is_part("Save") && !means("Save", "Save"));
        // the same letters may not count for the start and for the end
        assert!(!means("abcdefgh…fgh", "abcdefgh"));
    }
    #[test]
    fn a_text_is_shown_where_the_words_are() {
        let t = format!("{}Here stands the Heron. {}", "A line that says little. ".repeat(40), "And on it goes. ".repeat(40));
        let shown = text(&t, 60, Some("the heron"));
        assert!(shown.starts_with('…') && shown.ends_with('…') && shown.contains("stands the Heron."), "{shown}");
        assert!(text(&t, 60, None).starts_with("A line that") && text(&t, 60, Some("nowhere")).starts_with("A line that"));
        assert!(!text(&format!("{}end", "x".repeat(100)), 60, Some("end")).ends_with('…'));
        assert_eq!(text("short", 60, Some("or")), "short");
    }
    #[test]
    fn a_list_says_how_many_are_left_out() {
        let l: Vec<String> = (1..=5).map(|n| n.to_string()).collect();
        assert_eq!((list(&l, 3, ", ").as_str(), list(&l, 5, ", ").as_str()), ("1, 2, 3, and 2 more", "1, 2, 3, 4, 5"));
    }
}
