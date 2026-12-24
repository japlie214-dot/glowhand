//! `fill`: a whole form in one call. Each field is found by its name and written the way its kind needs, through the
//! app's own controls or, where it reports none, by the words beside a box on the picture.
use crate::error::{Fail, R};
use crate::{a11y, access, dispatch, kind_of, look, ocr, sleep, view_of, Args};
use crate::x::{Rect, X};

fn command(cmd: &str, w: u32, opt: &[(&str, &str)]) -> Args {
    Args { cmd: cmd.into(), opt: opt.iter().map(|(k, v)| (k.to_string(), v.to_string())).chain([("id".to_string(), w.to_string())]).collect() }
}

pub fn run(s: &X, w: u32, fields: &str, press: Option<&str>) -> R<()> {
    let mut done = vec![];
    let all: Vec<(&str, &str)> = fields.split('\u{1f}').map(|f| f.split_once('=').map(|(n, v)| (n.trim(), v)).filter(|p| !p.0.is_empty())
        .ok_or_else(|| Fail::new("BAD_FIELD", format!("cannot read the field {f:?}")).next("use --field \"NAME=VALUE\", once for each field; a check box takes on or off"))).collect::<R<_>>()?;
    for (name, value) in &all {
        if let Err(e) = one(s, w, name, value) {
            let e = e.found(format!("filled before it: {}", if done.is_empty() { "nothing".into() } else { done.join(", ") }));
            return Err(e.next(format!("then go on with the fields from {name:?} on")));
        }
        done.push(format!("{name:?}"));
    }
    if let Some(p) = press {
        let by = if access(s, w).is_ok_and(|(_, n)| n.iter().any(|n| n.name.trim().eq_ignore_ascii_case(p.trim()))) { "match" } else { "seen" };
        dispatch(&command("click", w, &[(by, p)]))?;
    }
    println!("FILLED {} field{}{}", all.len(), if all.len() == 1 { "" } else { "s" }, press.map(|p| format!(", then clicked {p:?}")).unwrap_or_default());
    Ok(())
}

fn one(s: &X, w: u32, name: &str, value: &str) -> R<()> {
    refuse_secret(name)?;
    let bare = |t: &str| t.trim().trim_end_matches(':').replace('_', "").to_lowercase();
    if let Ok((ax, nodes)) = access(s, w) {
        // the field itself, or the label it goes by
        let fields: Vec<&a11y::Node> = nodes.iter().filter(|n| bare(&n.name) == bare(name) && kind_of(&n.role).is_some_and(|k| !matches!(k, "btn" | "row" | "item" | "menu" | "tab" | "link")) && n.rect.2 > 1).collect();
        if fields.len() > 1 { return Err(Fail::new("AMBIGUOUS_CONTROL", format!("{} fields are named {name:?}", fields.len())).next("write that one with `set --match --nth`")) }
        if let Some(n) = fields.first() {
            let (role, exact) = (n.role.clone(), n.name.clone());
            let by = [("match", exact.as_str()), ("role", role.as_str())];
            return match kind_of(&role).unwrap_or("") {
                "check" | "toggle" | "radio" => {
                    let want = match value.trim().to_lowercase().as_str() { "on" | "yes" | "true" | "1" => "on", "off" | "no" | "false" | "0" => "off", _ => return Err(Fail::new("BAD_FIELD", format!("{name:?} is a {role}: it takes on or off, not {value:?}"))) };
                    dispatch(&command("click", w, &[&by[..], &[("want", want)]].concat()))
                }
                "combo" if ax.settable(n).is_none() || !ax.has_state(n.obj, a11y::EDITABLE) => {
                    dispatch(&command("click", w, &by))?;
                    sleep(700); // GTK drops a click on a menu that has just opened
                    dispatch(&command("click", w, &[("match", value)])).or_else(|_| dispatch(&command("click", w, &[("match", value), ("nth", "1")])))
                }
                _ => dispatch(&command("set", w, &[&by[..], &[("value", value)]].concat())),
            };
        }
        if nodes.iter().any(|n| matches!(n.role.as_str(), "text" | "entry") && !n.name.is_empty()) {
            let there: Vec<String> = nodes.iter().filter(|n| matches!(kind_of(&n.role), Some("input" | "check" | "combo" | "spin" | "slider" | "radio" | "toggle")) && !n.name.is_empty()).map(|n| format!("{:?}", n.name)).take(20).collect();
            return Err(Fail::new("CONTROL_NOT_FOUND", format!("no field is named {name:?}")).found(format!("fields here: {}", there.join(", "))));
        }
    }
    by_picture(s, w, name, value)
}

/// The box that belongs to a label: the nearest one to its right in the same row, or else right below it.
fn box_of<'a>(label: &Rect, boxes: impl Iterator<Item = &'a Rect>) -> Option<Rect> {
    let middle = label.y + label.h / 2;
    let right = |b: &Rect| (b.x + 2 >= label.x + label.w && b.y <= middle && middle <= b.y + b.h).then(|| b.x - label.x - label.w);
    let below = |b: &Rect| (b.y + 2 >= label.y + label.h && b.y - label.y - label.h <= label.h * 3 && b.x < label.x + label.w && label.x < b.x + b.w).then(|| 1000 + b.y - label.y);
    boxes.filter(|b| b.w > label.h * 2 && b.h >= label.h && b.h <= label.h * 5 + 20).filter_map(|b| Some((right(b).or_else(|| below(b))?, *b))).min_by_key(|p| p.0).map(|p| p.1)
}

/// Whatever the app says a field is, its name may tell that it is not ours to write.
fn refuse_secret(name: &str) -> R<()> {
    // "Card-number", "card_number" and "CardNumber" are one name; the short ones only count as a word of their own
    let mut spaced = String::new();
    let mut last = ' ';
    for c in name.chars() { if c.is_uppercase() && last.is_lowercase() { spaced.push(' ') } spaced.push(if c.is_alphanumeric() { c } else { ' ' }); last = c; }
    let spaced = spaced.to_lowercase();
    let joined: String = spaced.split_whitespace().collect();
    if spaced.split_whitespace().any(|t| ["pin", "cvv", "cvc", "csc", "secret", "token", "otp", "iban"].contains(&t))
        || ["password", "passwort", "passcode", "passphrase", "cardnumber", "cardno", "creditcard", "debitcard", "securitycode", "accountnumber", "apikey", "katasandi"].iter().any(|p| joined.contains(p)) {
        return Err(Fail::new("PASSWORD_FIELD", "this tool does not write passwords or card numbers").next("ask the user to type it"));
    }
    Ok(())
}

fn by_picture(s: &X, w: u32, name: &str, value: &str) -> R<()> {
    if !ocr::installed() { return Err(Fail::new("CONTROL_NOT_FOUND", format!("the app reports no field named {name:?}, and without tesseract its picture cannot be read"))) }
    let v = view_of(s, w, true)?;
    let bare = |t: &str| t.trim().trim_end_matches([':', '*', ' ']).to_lowercase();
    // the square of a check box is often read as a letter or two in front of its words
    let is = |t: &str| bare(t) == bare(name) || bare(t).split_once(' ').is_some_and(|(sign, rest)| sign.chars().count() <= 2 && rest == bare(name));
    let labels: Vec<&look::Thing> = v.things.iter().filter(|t| is(&t.name)).collect();
    let [label] = labels[..] else { return Err(Fail::new("CONTROL_NOT_FOUND", format!("{:?} is written {} times in the window", name, labels.len())).next(format!("click the field by its number from `look --id {w} --marks`, then `type`"))) };
    let field = box_of(&label.area, v.things.iter().filter(|t| t.kind == "box" || t.kind == "input").map(|t| &t.area))
        .ok_or_else(|| Fail::new("CONTROL_NOT_FOUND", format!("no field was seen beside or below {name:?}")).next(format!("a check box in an app that reports nothing: see whether it is on with `shot`, then `click --id {w} --x {} --y {}`", v.at.x + label.area.x + label.area.w / 2, v.at.y + label.area.y + label.area.h / 2)).next(format!("click the field by its number from `look --id {w} --marks`, then `type`")))?;
    let at = (v.at.x + field.x + field.w / 2, v.at.y + field.y + field.h / 2);
    dispatch(&command("click", w, &[("x", &at.0.to_string()), ("y", &at.1.to_string())]))?;
    dispatch(&command("key", w, &[("keys", "ctrl+a")]))?;
    dispatch(&command("type", w, &[("text", value)]))?;
    // read back off the picture
    sleep(250);
    let (_, pic) = s.picture(Rect { x: v.at.x + field.x - 4, y: v.at.y + field.y - 4, w: field.w + 8, h: field.h + 8 }, None)?;
    let got: String = ocr::read(&pic, "eng")?.iter().map(|l| ocr::joined(l)).collect::<Vec<_>>().join(" ");
    let letters = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    println!("{name:?} {}", if letters(&got) == letters(value) { "reads as written".into() } else { format!("could not be read back surely (it looks like {got:?}): check with `shot`") });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn secrets_are_known_however_they_are_written() {
        for n in ["Card number", "Card-number", "card_number", "CardNumber", "Credit card no.", "PIN", "Your PIN:", "New Password", "API key", "CVV2 / CVC"] { assert!(refuse_secret(n).is_err(), "{n}") }
        for n in ["Name", "Pinned", "Postcard text", "Spinning", "Opinion", "Number of cards"] { assert!(refuse_secret(n).is_ok(), "{n}") }
    }
    #[test]
    fn a_label_has_the_box_beside_it_or_else_below() {
        let r = |x, y, w, h| Rect { x, y, w, h };
        let boxes = [r(100, 10, 200, 26), r(320, 10, 200, 26), r(10, 90, 300, 26), r(10, 300, 300, 26)];
        assert_eq!(box_of(&r(10, 15, 60, 14), boxes.iter()), Some(boxes[0]));
        assert_eq!(box_of(&r(10, 70, 60, 14), boxes.iter()), Some(boxes[2]));
        assert_eq!(box_of(&r(10, 200, 60, 14), boxes.iter()), None);
    }
}
