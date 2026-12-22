//! Talk tables as JSON, exactly as neverwinter.nim's `nwn_tlk` writes and
//! reads them (and so as nasher keeps a talk table in a repository):
//! `{"language":0,"entries":[{"id":0,"text":"...","sound":"...","soundLen":1.5}]}`,
//! compact unless `--pretty`, with no line end after it.
//!
//! What `nwn_tlk` does, as measured (`tests/tlk.rs` in
//! `mg-corpus-tests` holds every shipped table to it):
//! - An entry is written when its text or its sound is not empty, whatever
//!   its flags say; `text` always, `sound` when it has one (its bytes up to
//!   the last that isn't NUL), `soundLen` when the length, rounded to four
//!   places, is above 0. The length is the table's 32-bit float, printed
//!   as Nim prints the 64-bit one it widens to.
//! - The text is read in `--nwn-encoding`'s codepage (windows-1252 unless
//!   it says otherwise), whatever the table's language. A byte the codepage
//!   has no character for goes out as the byte itself; a character it can't
//!   write comes in as its UTF-8 bytes.
//! - Read back, an entry's flags are those of what it has: text 1, a
//!   sound 2 and 4 (with a length or not); a length alone sets none. The
//!   table has as many entries as the highest `id` asks for (one when it
//!   has none); an `id` given twice takes the later entry. (Moonglow
//!   refuses a table whose highest `id` would leave more than a million
//!   lines empty, which `nwn_tlk` makes.) `language`,
//!   `entries`, each entry's `id` and `text` must be there, a `soundLen`
//!   must be a number with a point, not below 0.

use std::borrow::Cow;
use std::io::Write;

use mg_core::{Codepage, Language};

use crate::{FLAG_SOUND, FLAG_SOUND_LENGTH, FLAG_TEXT, Tlk, TlkEntry};

/// How a table is written as JSON: `nwn_tlk`'s `--nwn-encoding` and
/// `--pretty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JsonStyle {
    pub codepage: Codepage,
    pub pretty: bool,
}

impl Default for JsonStyle {
    fn default() -> Self {
        JsonStyle { codepage: Codepage::WINDOWS_1252, pretty: false }
    }
}

/// The table as `nwn_tlk` writes it. Not always UTF-8: a byte of the text
/// that the codepage has no character for is written as it is, as
/// `nwn_tlk` writes it.
pub fn to_json(tlk: &Tlk, style: JsonStyle) -> Vec<u8> {
    let mut out = Vec::new();
    let (nl, ind1, ind2, ind3, colon) =
        if style.pretty { ("\n", "  ", "    ", "      ", ": ") } else { ("", "", "", "", ":") };
    write!(out, "{{{nl}{ind1}\"language\"{colon}{},{nl}{ind1}\"entries\"{colon}[", tlk.language.0)
        .unwrap();
    let mut any = false;
    entries(tlk, style.codepage, |id, text, sound, length| {
        if any {
            out.push(b',');
        }
        any = true;
        write!(out, "{nl}{ind2}{{{nl}{ind3}\"id\"{colon}{id},{nl}{ind3}\"text\"{colon}").unwrap();
        mg_core::nim::escape_json_bytes(&mut out, text);
        if !sound.is_empty() {
            write!(out, ",{nl}{ind3}\"sound\"{colon}").unwrap();
            mg_core::nim::escape_json_bytes(&mut out, sound);
        }
        if length > 0.0 {
            write!(out, ",{nl}{ind3}\"soundLen\"{colon}").unwrap();
            if length.is_finite() {
                out.extend_from_slice(mg_core::nim::float(f64::from(length)).as_bytes());
            } else {
                out.extend_from_slice(b"\"inf\"");
            }
        }
        write!(out, "{nl}{ind2}}}").unwrap();
    });
    if any {
        write!(out, "{nl}{ind1}").unwrap();
    }
    write!(out, "]{nl}}}").unwrap();
    out
}

/// A table from JSON as `nwn_tlk` reads it, its text written in
/// `codepage`. A file that isn't UTF-8 throughout (a byte `nwn_tlk` wrote
/// as it was) is read with that byte kept.
pub fn from_json(text: &[u8], codepage: Codepage) -> Result<Tlk, String> {
    let json: serde_json::Value =
        serde_json::from_str(&with_raw_bytes(text)).map_err(|e| e.to_string())?;
    let language = json
        .get("language")
        .and_then(serde_json::Value::as_u64)
        .and_then(|l| u32::try_from(l).ok())
        .ok_or("\"language\" missing or not a number")?;
    let list = json
        .get("entries")
        .and_then(serde_json::Value::as_array)
        .ok_or("\"entries\" missing or not a list")?;
    let mut found: Vec<(usize, TlkEntry)> = Vec::with_capacity(list.len());
    for (n, e) in list.iter().enumerate() {
        let at = n + 1;
        let id = e
            .get("id")
            .and_then(serde_json::Value::as_u64)
            .filter(|&id| id < MAX_ENTRIES)
            .ok_or_else(|| format!("entry {at}: its \"id\" is missing or not a line's number"))?;
        let text = e
            .get("text")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("entry {at}: its \"text\" is missing or not text"))?;
        let sound = e.get("sound").and_then(serde_json::Value::as_str).unwrap_or_default();
        let mut entry = read_entry(text, sound, codepage);
        if let Some(length) = e.get("soundLen") {
            // (`"inf"`: an infinite length, as it is written.)
            let length = match length.as_str() {
                Some("inf") => Some(f64::INFINITY),
                _ => length.as_f64().filter(|_| length.is_f64()).filter(|l| *l >= 0.0),
            }
            .ok_or_else(|| format!("entry {at}: its \"soundLen\" is not a length (as 1.0)"))?;
            entry.sound_length = length as f32;
        }
        found.push((id as usize, entry));
    }
    assemble(Language(language), found)
}

/// A table of `language` of the entries found (by their lines' numbers):
/// as many lines as the highest asks for (one when there are none), an
/// entry given twice the later.
pub(crate) fn assemble(language: Language, found: Vec<(usize, TlkEntry)>) -> Result<Tlk, String> {
    let count = found.iter().map(|(id, _)| id + 1).max().unwrap_or(1);
    if count.saturating_sub(found.len()) > MAX_EMPTY_LINES {
        return Err(format!(
            "its highest \"id\", {}, leaves more than {MAX_EMPTY_LINES} lines of the table \
             empty (a table of {count} lines for {} entries)",
            count - 1,
            found.len()
        ));
    }
    let mut tlk = Tlk { language, entries: vec![TlkEntry::default(); count] };
    for (id, e) in found {
        tlk.entries[id] = e;
    }
    Ok(tlk)
}

/// JSON and CSV write the same nonempty lines. Build the codepage's
/// lookup table once and reuse the text buffer across the whole export.
pub(crate) fn entries(
    tlk: &Tlk,
    codepage: Codepage,
    mut emit: impl FnMut(usize, &[u8], &[u8], f32),
) {
    let chars = codepage.chars();
    let mut text = Vec::new();
    for (id, e) in tlk.entries.iter().enumerate() {
        // nwn_tlk drops only trailing NULs, unlike the game's sound_name.
        let end = e.sound.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
        let sound = &e.sound[..end];
        if e.text.is_empty() && sound.is_empty() {
            continue;
        }
        let length = ((f64::from(e.sound_length) * 10_000.0).round() / 10_000.0) as f32;
        let Some(chars) = &chars else {
            emit(id, codepage.decode(&e.text).as_bytes(), sound, length);
            continue;
        };
        if !codepage.is_table() && e.text.is_ascii() {
            emit(id, &e.text, sound, length);
            continue;
        }
        text.clear();
        for &b in &e.text {
            let c = chars[b as usize];
            if b >= 0x80 && ('\u{80}'..='\u{9f}').contains(&c) {
                text.push(b); // No mapping, keep the original byte.
            } else {
                text.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
            }
        }
        emit(id, &text, sound, length);
    }
}

pub(crate) fn read_entry(text: &str, sound: &str, codepage: Codepage) -> TlkEntry {
    let text = encode(text, Some(codepage));
    let mut sound = encode(sound, None);
    sound.truncate(16);
    let mut flags = if text.is_empty() { 0 } else { FLAG_TEXT };
    if !sound.is_empty() {
        flags |= FLAG_SOUND | FLAG_SOUND_LENGTH;
    }
    TlkEntry { text, sound, flags, ..Default::default() }
}

/// The most lines a table read holds: as many as a custom table's
/// StrRefs can name.
pub(crate) const MAX_ENTRIES: u64 = 1 << 24;

/// The most empty lines a table read may have beyond those it lists: one
/// entry with `id` 16777215 would otherwise make a table of 16 million
/// lines (a gigabyte) from a few bytes. A table listed densely may still
/// have up to [`MAX_ENTRIES`] lines.
const MAX_EMPTY_LINES: usize = 1 << 20;

/// Where a byte that isn't part of UTF-8 stands in text read from JSON
/// (`with_raw_bytes`): a private-use character of its own, read back as
/// the byte.
const RAW: u32 = 0x10_FF00;

/// The text of a file that isn't UTF-8 throughout, each stray byte as the
/// character that stands for it.
pub(crate) fn with_raw_bytes(text: &[u8]) -> Cow<'_, str> {
    if let Ok(text) = std::str::from_utf8(text) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for chunk in text.utf8_chunks() {
        out.push_str(chunk.valid());
        out.extend(chunk.invalid().iter().filter_map(|&b| char::from_u32(RAW + u32::from(b))));
    }
    Cow::Owned(out)
}

/// A sound keeps its bytes. For text, nwn_tlk uses the codepage where
/// it can and keeps unmappable characters and C1 controls as UTF-8.
fn encode(s: &str, codepage: Option<Codepage>) -> Vec<u8> {
    if s.is_ascii() && !codepage.is_some_and(|cp| cp.is_table()) {
        return s.as_bytes().to_vec();
    }
    // Try a whole line first for the game's Western codepages. A module
    // table can remap even ASCII. Stateful encodings work one character
    // at a time as before.
    let c1 = |c| ('\u{80}'..='\u{9f}').contains(&c);
    if let Some(cp) = codepage
        && (cp.is_table() || cp == Codepage::WINDOWS_1252 || cp == Codepage::WINDOWS_1250)
        && !s.chars().any(|c| c1(c) || u32::from(c) >= RAW)
        && let Some(bytes) = cp.encode(s)
    {
        return bytes.into_owned();
    }
    let mut out = Vec::with_capacity(s.len());
    let mut buf = [0u8; 4];
    for c in s.chars() {
        let one = c.encode_utf8(&mut buf);
        if let Some(b) = u32::from(c).checked_sub(RAW) {
            out.push(b as u8);
        } else if !c1(c)
            && let Some(bytes) = codepage.and_then(|cp| cp.encode(one))
        {
            out.extend_from_slice(&bytes);
        } else {
            out.extend_from_slice(one.as_bytes());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(flags: u32, text: &[u8], sound: &[u8], length: f32) -> TlkEntry {
        TlkEntry {
            flags,
            text: text.into(),
            sound: sound.into(),
            sound_length: length,
            ..Default::default()
        }
    }

    /// What `nwn_tlk -k json` wrote for these entries (measured).
    #[test]
    fn written_as_nwn_tlk_writes_it() {
        let mut t = Tlk::new(Language::ENGLISH);
        t.entries = vec![
            entry(0, b"text without flag", b"", 0.0),
            entry(1, b"", b"", 0.0),
            entry(0, b"", b"snd_noflag", 0.0),
            entry(1, b"len", b"", 1.1),
            entry(1, b"ctl \0\x01\x1f\x7f end / \\ \xe9 \x80 \x81", b"", 0.0),
            entry(7, b"floats", b"a", 1e-5),
            entry(7, b"floats", b"a", 123456789.0),
            entry(7, b"floats", b"a", 3.0e20),
            entry(7, b"floats", b"a", 0.1),
            entry(0, b"", b"", 5.0),
            entry(0, b"", b"", 0.0),
        ];
        let json = to_json(&t, JsonStyle::default());
        let expected: &[u8] =
            b"{\"language\":0,\"entries\":[{\"id\":0,\"text\":\"text without flag\"},\
            {\"id\":2,\"text\":\"\",\"sound\":\"snd_noflag\"},\
            {\"id\":3,\"text\":\"len\",\"soundLen\":1.100000023841858},\
            {\"id\":4,\"text\":\"ctl \\u0000\\u0001\\u001F\x7f end / \\\\ \xc3\xa9 \xe2\x82\xac \x81\"},\
            {\"id\":5,\"text\":\"floats\",\"sound\":\"a\"},\
            {\"id\":6,\"text\":\"floats\",\"sound\":\"a\",\"soundLen\":123456792.0},\
            {\"id\":7,\"text\":\"floats\",\"sound\":\"a\",\"soundLen\":3.000000060122632e+20},\
            {\"id\":8,\"text\":\"floats\",\"sound\":\"a\",\"soundLen\":0.10000000149011612}]}";
        assert_eq!(json, expected);
        // Read back: the bytes it had, the flags of what it has.
        let back = from_json(&json, Codepage::WINDOWS_1252).unwrap();
        assert_eq!(back.entries.len(), 9);
        assert_eq!(back.entries[4].text, t.entries[4].text);
        assert_eq!(back.entries[0].flags, FLAG_TEXT);
        assert_eq!(back.entries[2].flags, FLAG_SOUND | FLAG_SOUND_LENGTH);
        assert_eq!((back.entries[3].flags, back.entries[3].sound_length), (FLAG_TEXT, 1.1));
        assert_eq!(to_json(&back, JsonStyle::default()), json, "the same again");

        // An encoding.2da can swap ASCII letters and assign one a second
        // byte. On import, the last byte assigned to that letter wins.
        let mut chars = Codepage::default().chars().unwrap();
        chars.swap(b'a' as usize, b'b' as usize);
        chars[192] = 'A';
        let codepage = Codepage::table(chars);
        t.entries = vec![entry(7, b"ab\xc0", b"abc", 1.0)];
        let json = to_json(&t, JsonStyle { codepage, pretty: false });
        assert!(String::from_utf8_lossy(&json).contains("baA"));
        assert_eq!(from_json(&json, codepage).unwrap(), t);
    }

    #[test]
    fn sound_lengths_as_nim_writes_them() {
        // Lengths rounded to four places (in 64 bits), then a 32-bit float.
        let cases: [(f32, Option<&str>); 12] = [
            (9e-5, Some("0.00009999999747378752")),
            (1.1e-5, None),
            (5e-5, None),
            (-1.0, None),
            (f32::NAN, None),
            (0.00015, Some("0.00019999999494757503")),
            (2.00015, Some("2.0000998973846436")),
            (1.00005, Some("1.0")),
            (7.0, Some("7.0")),
            (1e17, Some("99999998430674940.0")),
            (1.2345e17, Some("1.2344999588082483e+17")),
            (3e38, Some("3.0000000054977558e+38")),
        ];
        for (length, written) in cases {
            let mut t = Tlk::new(Language::ENGLISH);
            t.entries = vec![entry(7, b"f", b"a", length)];
            let json = String::from_utf8(to_json(&t, JsonStyle::default())).unwrap();
            let got = json.split_once("\"soundLen\":").map(|(_, r)| r.trim_end_matches("}]}"));
            assert_eq!(got, written, "{length}");
        }
    }

    /// One entry with the highest `id` would make a table of 16 million
    /// lines: refused past a million empty lines, with the `id` named.
    #[test]
    fn a_far_id_alone_is_refused() {
        let json = |id: usize| format!(r#"{{"language":0,"entries":[{{"id":{id},"text":"x"}}]}}"#);
        let far = from_json(json(16_777_215).as_bytes(), Codepage::WINDOWS_1252).unwrap_err();
        assert!(far.contains("16777215"), "{far}");
        let t = from_json(json(MAX_EMPTY_LINES).as_bytes(), Codepage::WINDOWS_1252).unwrap();
        assert_eq!(t.entries.len(), MAX_EMPTY_LINES + 1);
        assert!(from_json(json(MAX_EMPTY_LINES + 1).as_bytes(), Codepage::WINDOWS_1252).is_err());
    }

    #[test]
    fn pretty_as_nwn_tlk_writes_it() {
        let mut t = Tlk::new(Language::ENGLISH);
        t.entries = vec![entry(1, b"A", b"", 0.0), entry(7, b"B", b"vo", 1.5)];
        let style = JsonStyle { pretty: true, ..Default::default() };
        let json = String::from_utf8(to_json(&t, style)).unwrap();
        assert_eq!(
            json,
            "{\n  \"language\": 0,\n  \"entries\": [\n    {\n      \"id\": 0,\n      \"text\": \
             \"A\"\n    },\n    {\n      \"id\": 1,\n      \"text\": \"B\",\n      \"sound\": \
             \"vo\",\n      \"soundLen\": 1.5\n    }\n  ]\n}"
        );
        let empty = Tlk::new(Language::ENGLISH);
        let json = String::from_utf8(to_json(&empty, style)).unwrap();
        assert_eq!(json, "{\n  \"language\": 0,\n  \"entries\": []\n}");
        assert_eq!(to_json(&empty, JsonStyle::default()), b"{\"language\":0,\"entries\":[]}");
    }

    /// What `nwn_tlk` made of these (measured with `-k debug`).
    #[test]
    fn read_as_nwn_tlk_reads_it() {
        let text = r#"{"language":4,"entries":[{"id":3,"text":""},{"id":1,"text":"a\u0001b\r\n","soundLen":0.5},
            {"id":6,"text":"","sound":"s"},{"id":1,"text":"dup"},{"id":0,"text":"x","sound":"abcdefghijklmnopqrs"},
            {"id":2,"text":"€Ā\u0081","extra":1}]}"#;
        let t = from_json(text.as_bytes(), Codepage::WINDOWS_1252).unwrap();
        assert_eq!((t.language, t.entries.len()), (Language::SPANISH, 7));
        assert_eq!((t.entries[1].text.as_slice(), t.entries[1].sound_length), (&b"dup"[..], 0.0));
        assert_eq!(t.entries[3].flags, 0);
        assert_eq!(t.entries[5], TlkEntry::default());
        assert_eq!(t.entries[6].sound, b"s");
        assert_eq!(t.entries[6].flags, FLAG_SOUND | FLAG_SOUND_LENGTH);
        assert_eq!(t.entries[0].sound, b"abcdefghijklmnop");
        // € written, Ā and the C1 control as their UTF-8.
        assert_eq!(t.entries[2].text, b"\x80\xc4\x80\xc2\x81");
        // Polish text in windows-1252 (nwn_tlk's default): as UTF-8.
        let t = from_json(
            "{\"language\":5,\"entries\":[{\"id\":0,\"text\":\"ł\"}]}".as_bytes(),
            Codepage::WINDOWS_1252,
        )
        .unwrap();
        assert_eq!(t.entries[0].text, "ł".as_bytes());
        let t = from_json(
            "{\"language\":5,\"entries\":[{\"id\":0,\"text\":\"ł\"}]}".as_bytes(),
            Codepage::WINDOWS_1250,
        )
        .unwrap();
        assert_eq!(t.entries[0].text, b"\xb3");
        // A stray byte (one nwn_tlk wrote as it was) is kept.
        let t = from_json(
            b"{\"language\":0,\"entries\":[{\"id\":0,\"text\":\"\x81z\xe9\"}]}",
            Codepage::WINDOWS_1252,
        )
        .unwrap();
        assert_eq!(t.entries[0].text, b"\x81z\xe9");
        // No entries: one, empty.
        let t = from_json(b"{\"language\":0,\"entries\":[]}", Codepage::WINDOWS_1252).unwrap();
        assert_eq!(t.entries, [TlkEntry::default()]);
        // What nwn_tlk refuses.
        for bad in [
            r#"{"entries":[]}"#,
            r#"{"language":0}"#,
            r#"{"language":0,"entries":[{"text":"x"}]}"#,
            r#"{"language":0,"entries":[{"id":0,"sound":"s"}]}"#,
            r#"{"language":0,"entries":[{"id":0,"text":"x","soundLen":1}]}"#,
            r#"{"language":0,"entries":[{"id":0,"text":"x","soundLen":-2.5}]}"#,
            r#"{"language":0,"entries":[{"id":99999999,"text":"x"}]}"#,
            "{",
        ] {
            assert!(from_json(bad.as_bytes(), Codepage::WINDOWS_1252).is_err(), "{bad}");
        }
    }

    /// The file nwn_tlk made of this JSON, field for field (`-k debug`):
    /// the entry with a sound and no text points at the text's end.
    #[test]
    fn compiled_as_nwn_tlk_compiles_it() {
        let text = r#"{"language": 0, "entries": [{"id": 0, "text": "Fenwick's Ferry"},
            {"id": 2, "text": "A line\nwith \"quotes\" and é / slash\ttab", "sound": "vo_line", "soundLen": 1.5},
            {"id": 5, "text": "", "sound":"x"},{"id": 7, "text": "len only", "soundLen": 2.0}]}"#;
        let t = from_json(text.as_bytes(), Codepage::WINDOWS_1252).unwrap();
        let bytes = t.to_bytes_as_nwn_tlk().unwrap();
        let field = |entry: usize, at: usize| {
            let o = 20 + 40 * entry + at;
            u32::from_le_bytes(bytes[o..o + 4].try_into().unwrap())
        };
        // (Flags, then the offset and size of the text.)
        let expected = [
            (1, 0, 15),
            (0, 0, 0),
            (7, 15, 38),
            (0, 0, 0),
            (0, 0, 0),
            (6, 53, 0),
            (0, 0, 0),
            (1, 53, 8),
        ];
        for (n, (flags, offset, size)) in expected.into_iter().enumerate() {
            assert_eq!(
                (field(n, 0), field(n, 28), field(n, 32)),
                (flags, offset, size),
                "entry {n}"
            );
        }
        assert_eq!(f32::from_bits(field(7, 36)), 2.0, "a length without a sound is kept");
        // (Moonglow's own writing points such an entry at 0.)
        let ours = t.to_bytes().unwrap();
        assert_eq!(&ours[20 + 40 * 5 + 28..20 + 40 * 5 + 32], &[0, 0, 0, 0]);
    }

    /// A sound length of +infinity (`7F800000`, a damaged table's or
    /// another tool's) is written, not a panic: as `nwn_tlk` writes it,
    /// the text `"inf"`, which reads back to the same table; the CSV has
    /// `inf`.
    #[test]
    fn an_infinite_sound_length_is_written_and_read_back() {
        let mut tlk = Tlk::new(Language::ENGLISH);
        tlk.entries.push(entry(FLAG_TEXT | FLAG_SOUND_LENGTH, b"x", b"vo", f32::INFINITY));
        tlk.entries.push(entry(FLAG_TEXT, b"y", b"", f32::NAN));
        for style in [JsonStyle::default(), JsonStyle { pretty: true, ..JsonStyle::default() }] {
            let json = to_json(&tlk, style);
            let text = String::from_utf8(json.clone()).unwrap();
            assert!(text.contains("\"soundLen\"") && text.contains("\"inf\""), "{text}");
            let back = from_json(&json, style.codepage).unwrap();
            assert_eq!(back.entries[0].sound_length, f32::INFINITY);
            assert_eq!(back.entries[0].text, b"x");
            assert_eq!(to_json(&back, style), json);
        }
        let csv = String::from_utf8(crate::csv::to_csv(&tlk, Codepage::default())).unwrap();
        assert!(csv.starts_with("0,\"vo\",inf,"), "{csv}");
    }
}
