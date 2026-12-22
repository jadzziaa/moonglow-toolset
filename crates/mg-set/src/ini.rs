//! The INI dialect of tileset (`.set`) files: `[SECTION]` headers and
//! `Key=Value` lines, `;` comments on their own lines, CRLF or LF. Section and
//! key lookups ignore ASCII case; order and duplicates are kept.

pub(crate) fn header(line: &str) -> Option<&str> {
    line.trim().strip_prefix('[')?.strip_suffix(']').map(str::trim)
}

/// The two sides as written, including spacing for in-place edits.
pub(crate) fn pair(line: &str) -> Option<(&str, &str)> {
    if line.trim_start().starts_with([';', '#']) {
        return None;
    }
    line.split_once('=')
}

/// A `[SECTION]` with its entries in file order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    pub entries: Vec<(String, String)>,
}

impl Section {
    /// The first value for a key (trimmed; may be empty).
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.as_str())
    }

    /// A value parsed like the game's integer reader (sign, digits, trailing
    /// junk ignored); `None` if missing or not a number.
    pub fn int(&self, key: &str) -> Option<i32> {
        mg_core::num::parse_decimal(self.get(key)?)
    }

    /// A value parsed as a float (the longest valid prefix, found in one
    /// pass: a value of a megabyte is read once).
    pub fn float(&self, key: &str) -> Option<f32> {
        mg_core::num::parse_float(self.get(key)?)
    }

    /// A non-empty string value.
    pub fn text(&self, key: &str) -> Option<&str> {
        self.get(key).filter(|v| !v.is_empty())
    }
}

/// A parsed INI file: sections in file order (entries before the first header
/// go into a section with an empty name).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ini {
    pub sections: Vec<Section>,
}

impl Ini {
    pub fn parse(text: &str) -> Ini {
        Self::from_lines(text.lines())
    }

    pub(crate) fn from_lines<'a>(lines: impl Iterator<Item = &'a str>) -> Ini {
        let mut sections = vec![Section::default()];
        for line in lines {
            if let Some(name) = header(line) {
                sections.push(Section { name: name.to_string(), entries: Vec::new() });
            } else if let Some((k, v)) = pair(line) {
                let current = sections.last_mut().expect("at least one section");
                current.entries.push((k.trim().to_string(), v.trim().to_string()));
            }
            // Other lines carry no data; the game ignores them too.
        }
        if sections[0].entries.is_empty() {
            sections.remove(0);
        }
        Ini { sections }
    }

    /// The first section with this name.
    pub fn section(&self, name: &str) -> Option<&Section> {
        self.sections.iter().find(|s| s.name.eq_ignore_ascii_case(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_and_values() {
        let ini = Ini::parse(
            "; comment\r\n[GENERAL]\r\nName=TTR01\r\nCount = 3\r\nEmpty=\r\n\r\n[tile0]\nModel=a;b\nX=1.5f\nN=-4x\n",
        );
        let g = ini.section("general").unwrap();
        assert_eq!(g.get("name"), Some("TTR01"));
        assert_eq!(g.int("COUNT"), Some(3));
        assert_eq!(g.get("Empty"), Some(""));
        assert_eq!(g.text("Empty"), None);
        let t = ini.section("TILE0").unwrap();
        assert_eq!(t.get("Model"), Some("a;b"), "no inline comments");
        assert_eq!(t.float("X"), Some(1.5));
        assert_eq!(t.int("N"), Some(-4));
        assert!(ini.section("nope").is_none());
    }

    /// A value of 200 KB is read at once, not once for each prefix of it.
    #[test]
    fn a_long_value_is_read_at_once() {
        let long = format!("{}{}", "1".repeat(100_000), "x".repeat(100_000));
        let ini = Ini::parse(&format!("[GENERAL]\nTransition={long}\nHeight=1.5f\nN={long}\n"));
        let g = ini.section("GENERAL").unwrap();
        let started = std::time::Instant::now();
        assert_eq!(g.float("Transition"), Some(f32::INFINITY));
        assert_eq!(g.float("Height"), Some(1.5));
        assert_eq!(g.int("N"), None);
        assert!(started.elapsed() < std::time::Duration::from_millis(500));
    }
}
