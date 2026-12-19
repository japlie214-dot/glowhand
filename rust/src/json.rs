//! Just enough JSON for `doctor --json` and the MCP server, so the tool needs no extra crate.
#[derive(Debug, PartialEq)]
pub enum J { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<J>), Obj(Vec<(String, J)>) }

impl J {
    pub fn get(&self, key: &str) -> Option<&J> { match self { J::Obj(o) => o.iter().find(|p| p.0 == key).map(|p| &p.1), _ => None } }
    pub fn str(&self) -> Option<&str> { match self { J::Str(s) => Some(s), _ => None } }
    #[cfg(test)]
    pub fn arr(&self) -> Option<&[J]> { match self { J::Arr(a) => Some(a), _ => None } }
    /// The value as JSON text again (used to echo a request id).
    pub fn text(&self) -> String {
        match self {
            J::Null => "null".into(), J::Bool(b) => b.to_string(), J::Num(n) => n.to_string(), J::Str(s) => quote(s),
            J::Arr(a) => format!("[{}]", a.iter().map(J::text).collect::<Vec<_>>().join(",")),
            J::Obj(o) => format!("{{{}}}", o.iter().map(|(k, v)| format!("{}:{}", quote(k), v.text())).collect::<Vec<_>>().join(",")),
        }
    }
}

pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"), '\n' => out.push_str("\\n"), '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if (c as u32) < 32 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn parse(s: &str) -> Option<J> {
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    let v = value(&c, &mut i, 0)?;
    skip(&c, &mut i);
    (i == c.len()).then_some(v)
}
fn skip(c: &[char], i: &mut usize) { while c.get(*i).is_some_and(|c| c.is_whitespace()) { *i += 1 } }
fn eat(c: &[char], i: &mut usize, want: char) -> bool { skip(c, i); if c.get(*i) == Some(&want) { *i += 1; true } else { false } }
fn value(c: &[char], i: &mut usize, depth: u32) -> Option<J> {
    if depth > 32 { return None }
    skip(c, i);
    match *c.get(*i)? {
        '"' => string(c, i).map(J::Str),
        '[' => {
            *i += 1;
            let mut a = vec![];
            if eat(c, i, ']') { return Some(J::Arr(a)) }
            loop { a.push(value(c, i, depth + 1)?); if eat(c, i, ']') { return Some(J::Arr(a)) } if !eat(c, i, ',') { return None } }
        }
        '{' => {
            *i += 1;
            let mut o = vec![];
            if eat(c, i, '}') { return Some(J::Obj(o)) }
            loop {
                skip(c, i);
                let k = string(c, i)?;
                if !eat(c, i, ':') { return None }
                o.push((k, value(c, i, depth + 1)?));
                if eat(c, i, '}') { return Some(J::Obj(o)) }
                if !eat(c, i, ',') { return None }
            }
        }
        _ => {
            let start = *i;
            while c.get(*i).is_some_and(|c| c.is_ascii_alphanumeric() || "+-.".contains(*c)) { *i += 1 }
            let word: String = c[start..*i].iter().collect();
            match word.as_str() { "null" => Some(J::Null), "true" => Some(J::Bool(true)), "false" => Some(J::Bool(false)), w => w.parse().ok().map(J::Num) }
        }
    }
}
fn hex4(c: &[char], i: &mut usize) -> Option<u32> {
    let h: String = c.get(*i..*i + 4)?.iter().collect();
    *i += 4;
    u32::from_str_radix(&h, 16).ok()
}
fn string(c: &[char], i: &mut usize) -> Option<String> {
    if c.get(*i) != Some(&'"') { return None }
    *i += 1;
    let mut out = String::new();
    loop {
        let ch = *c.get(*i)?;
        *i += 1;
        match ch {
            '"' => return Some(out),
            '\\' => {
                let e = *c.get(*i)?;
                *i += 1;
                out.push(match e {
                    'n' => '\n', 't' => '\t', 'r' => '\r', 'b' => '\u{8}', 'f' => '\u{c}',
                    'u' => {
                        let mut n = hex4(c, i)?;
                        if (0xd800..0xdc00).contains(&n) && c.get(*i..*i + 2) == Some(&['\\', 'u'][..]) {
                            *i += 2;
                            let low = hex4(c, i)?;
                            n = 0x10000 + ((n - 0xd800) << 10) + low.checked_sub(0xdc00)?;
                        }
                        char::from_u32(n).unwrap_or('\u{fffd}')
                    }
                    other => other,
                });
            }
            other => out.push(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_a_request() {
        let v = parse(r#"{"id":1,"method":"tools/call","params":{"arguments":{"args":["type","a\"b\né😀"]}}}"#).unwrap();
        let args = v.get("params").unwrap().get("arguments").unwrap().get("args").unwrap().arr().unwrap();
        assert_eq!(args[1].str(), Some("a\"b\né😀"));
        assert_eq!(v.get("id").unwrap().text(), "1");
    }
    #[test]
    fn rejects_garbage_and_round_trips() {
        assert_eq!(parse("{\"a\":"), None);
        assert_eq!(parse(&quote("x\u{1}\\\"")), Some(J::Str("x\u{1}\\\"".into())));
    }
}
