//! Borrowing the clipboard: everything on it is saved, in every format (a picture, files, formatted text), and put
//! back afterwards, unless something new has been copied in the meantime.
use crate::error::{x, R};
use crate::x::{sleep, X};
use std::time::{Duration, Instant};
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::wrapper::ConnectionExt as _;

/// More than this on the clipboard is not carried over.
const LIMIT: usize = 32 << 20;

/// One format the clipboard is offered in.
#[derive(Debug, PartialEq)]
pub struct Item { pub target: u32, pub kind: u32, pub format: u8, pub data: Vec<u8> }

pub fn encode(items: &[Item]) -> Vec<u8> {
    let mut out = vec![];
    for i in items {
        for n in [i.target, i.kind, u32::from(i.format), i.data.len() as u32] { out.extend_from_slice(&n.to_le_bytes()) }
        out.extend_from_slice(&i.data);
    }
    out
}
pub fn decode(mut b: &[u8]) -> Vec<Item> {
    let mut out = vec![];
    while b.len() >= 16 {
        let n = |k: usize| u32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
        let (target, kind, format, len) = (n(0), n(4), n(8) as u8, n(12) as usize);
        let Some(data) = b.get(16..16 + len) else { break };
        out.push(Item { target, kind, format, data: data.to_vec() });
        b = &b[16 + len..];
    }
    out
}

/// What a glance at the clipboard finds.
pub enum Held { Text(String), Secret, Other(String) }

impl X {
    /// When the clipboard was last filled, if its owner says so.
    pub fn clipboard_time(&self) -> Option<u32> {
        if self.owner(self.atom("CLIPBOARD").ok()?) == 0 { return Some(0) }
        let w = self.window_for_clipboard().ok()?;
        let i = self.fetch(w, self.atom("TIMESTAMP").ok()?).ok()??;
        Some(u32::from_ne_bytes(i.data.get(..4)?.try_into().ok()?))
    }
    pub fn clipboard_peek(&self) -> Option<Held> {
        if self.owner(self.atom("CLIPBOARD").ok()?) == 0 { return None }
        let w = self.window_for_clipboard().ok()?;
        let list = self.fetch(w, self.atom("TARGETS").ok()?).ok()??;
        let kinds: Vec<u32> = list.data.chunks_exact(4).map(|c| u32::from_ne_bytes([c[0], c[1], c[2], c[3]])).collect();
        // how password managers mark what nobody should see
        if kinds.contains(&self.atom("x-kde-passwordManagerHint").ok()?) { return Some(Held::Secret) }
        if kinds.contains(&self.atom("text/uri-list").ok()?) { return Some(Held::Other("files".into())) }
        let utf8 = self.atom("UTF8_STRING").ok()?;
        if kinds.contains(&utf8) { return Some(Held::Text(String::from_utf8_lossy(&self.fetch(w, utf8).ok()??.data).into_owned())) }
        if kinds.contains(&self.atom("image/png").ok()?) { return Some(Held::Other("a picture".into())) }
        Some(Held::Other("something that is not text".into()))
    }
    fn window_for_clipboard(&self) -> R<Window> {
        let w = x(self.c.generate_id(), "creating a helper window")?;
        let aux = CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE);
        x(self.c.create_window(0, w, self.root, 0, 0, 1, 1, 0, WindowClass::INPUT_ONLY, 0, &aux), "creating a helper window")?;
        x(self.c.flush(), "creating a helper window")?;
        Ok(w)
    }

    fn next_event(&self, end: Instant) -> R<Option<Event>> {
        while Instant::now() < end {
            match x(self.c.poll_for_event(), "reading the clipboard")? { Some(e) => return Ok(Some(e)), None => sleep(5) }
        }
        Ok(None)
    }

    /// The clipboard in one format, or nothing if its owner does not give it.
    fn fetch(&self, w: Window, target: u32) -> R<Option<Item>> {
        let (clip, dest, incr) = (self.atom("CLIPBOARD")?, self.atom("GLOWHAND_PASTE")?, self.atom("INCR")?);
        x(self.c.delete_property(w, dest), "reading the clipboard")?;
        x(self.c.convert_selection(w, clip, target, dest, x11rb::CURRENT_TIME), "reading the clipboard")?;
        x(self.c.flush(), "reading the clipboard")?;
        let end = Instant::now() + Duration::from_millis(1500);
        loop {
            match self.next_event(end)? {
                Some(Event::SelectionNotify(e)) if e.requestor == w && e.target == target => { if e.property == 0 { return Ok(None) } break }
                Some(_) => {}
                None => return Ok(None),
            }
        }
        let take = || -> R<GetPropertyReply> { Ok(x(x(self.c.get_property(true, w, dest, AtomEnum::ANY, 0, (LIMIT / 4) as u32), "reading the clipboard")?.reply(), "reading the clipboard")?) };
        let first = take()?;
        if first.type_ != incr { return Ok((first.bytes_after == 0).then(|| Item { target, kind: first.type_, format: first.format, data: first.value })) }
        // large contents come in pieces, each announced by the property appearing again; an empty one ends them
        let mut item = Item { target, kind: 0, format: 8, data: vec![] };
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            match self.next_event(end)? {
                Some(Event::PropertyNotify(e)) if e.window == w && e.atom == dest && e.state == Property::NEW_VALUE => {
                    let piece = take()?;
                    if piece.type_ == 0 { continue } // the announcement of the INCR marker itself
                    if piece.value.is_empty() { return Ok((item.data.len() <= LIMIT).then_some(item)) }
                    (item.kind, item.format) = (piece.type_, piece.format);
                    if item.data.len() <= LIMIT { item.data.extend(piece.value) }
                }
                Some(_) => {}
                None => return Ok(None),
            }
        }
    }

    /// Everything on the clipboard, and whether some of it could not be taken.
    pub fn clipboard_save(&self) -> R<(Vec<Item>, bool)> {
        if self.owner(self.atom("CLIPBOARD")?) == 0 { return Ok((vec![], false)) }
        let w = self.window_for_clipboard()?;
        let Some(list) = self.fetch(w, self.atom("TARGETS")?)? else { return Ok((vec![], true)) };
        let skip = [self.atom("TARGETS")?, self.atom("MULTIPLE")?, self.atom("TIMESTAMP")?, self.atom("SAVE_TARGETS")?];
        let (mut items, mut lost, mut total) = (vec![], false, 0usize);
        let fits = self.c.maximum_request_bytes().saturating_sub(64);
        for t in list.data.chunks_exact(4).map(|c| u32::from_ne_bytes([c[0], c[1], c[2], c[3]])).filter(|t| !skip.contains(t)).take(64) {
            match self.fetch(w, t)? {
                Some(i) if i.data.len() <= fits && total + i.data.len() <= LIMIT => { total += i.data.len(); items.push(i) }
                _ => lost = true,
            }
        }
        Ok((items, lost))
    }

    pub fn clipboard_text_items(&self, text: &str) -> R<Vec<Item>> {
        let utf8 = self.atom("UTF8_STRING")?;
        Ok([utf8, u32::from(AtomEnum::STRING)].into_iter().map(|t| Item { target: t, kind: t, format: 8, data: text.as_bytes().to_vec() }).collect())
    }

    /// Own the clipboard and answer requests until another program takes it. Runs in a background process.
    pub fn clipboard_serve(&self, items: &[Item]) -> R<()> {
        let (clip, targets) = (self.atom("CLIPBOARD")?, self.atom("TARGETS")?);
        let w = self.window_for_clipboard()?;
        x(self.c.set_selection_owner(w, clip, x11rb::CURRENT_TIME), "taking the clipboard")?;
        x(self.c.flush(), "taking the clipboard")?;
        loop {
            match x(self.c.wait_for_event(), "serving the clipboard")? {
                Event::SelectionClear(_) => return Ok(()),
                Event::SelectionRequest(q) => {
                    let prop = if q.property == 0 { q.target } else { q.property };
                    let mut ok = true;
                    if q.target == targets {
                        let all: Vec<u32> = std::iter::once(targets).chain(items.iter().map(|i| i.target)).collect();
                        let _ = self.c.change_property32(PropMode::REPLACE, q.requestor, prop, AtomEnum::ATOM, &all);
                    } else if let Some(i) = items.iter().find(|i| i.target == q.target) {
                        let units = i.data.len() / (usize::from(i.format.max(8)) / 8);
                        let _ = self.c.change_property(PropMode::REPLACE, q.requestor, prop, i.kind, i.format.max(8), units as u32, &i.data);
                    } else { ok = false }
                    let n = SelectionNotifyEvent { response_type: SELECTION_NOTIFY_EVENT, sequence: 0, time: q.time,
                        requestor: q.requestor, selection: q.selection, target: q.target, property: if ok { prop } else { 0 } };
                    let _ = self.c.send_event(false, q.requestor, EventMask::NO_EVENT, n);
                    let _ = self.c.flush();
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn items_survive_the_pipe() {
        let items = vec![Item { target: 5, kind: 6, format: 8, data: b"a\0b".to_vec() }, Item { target: 7, kind: 4, format: 32, data: vec![] }];
        assert_eq!(decode(&encode(&items)), items);
        assert!(decode(b"short").is_empty());
    }
}
