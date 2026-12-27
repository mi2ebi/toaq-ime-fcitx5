use std::range::Range;

use unicode_normalization::UnicodeNormalization as _;

use crate::{defaults, tone::Tone};

pub(crate) struct Letter {
    base: char,
    tone: Option<Tone>,
    underdot: bool,
}
impl Letter {
    pub(crate) const fn new(c: char) -> Self { Self { base: c, tone: None, underdot: false } }

    pub(crate) const fn is_vowel(&self) -> bool {
        matches!(
            self.base,
            'A' | 'E' | 'I' | 'O' | 'U' | 'Y' | 'a' | 'e' | 'i' | 'ı' | 'o' | 'u' | 'y'
        )
    }
}

#[derive(Default)]
pub(crate) struct Word {
    inner: Vec<Letter>,
    last_tap: Option<Tone>,
    suppress_default: bool,
}
impl Word {
    pub(crate) const fn is_empty(&self) -> bool { self.inner.is_empty() }

    pub(crate) fn push(&mut self, c: char) {
        debug_assert!(c.is_ascii(), "passed non-ascii char `{c}`");
        self.push_literal(match c {
            'i' => 'ı',
            'w' => 'ꝡ',
            'W' => 'Ꝡ',
            'x' => '’',
            _ => c,
        });
    }

    pub(crate) fn push_literal(&mut self, c: char) {
        self.inner.push(Letter::new(c));
        self.last_tap = None;
    }

    pub(crate) const fn suppress_default(&mut self) { self.suppress_default = true; }

    pub(crate) fn backspace(&mut self) -> bool {
        if self.inner.pop().is_some() {
            self.last_tap = None;
            true
        } else {
            false
        }
    }

    pub(crate) fn nuclei(&self) -> Vec<Range<usize>> {
        let mut nuclei = Vec::new();
        let mut start = None;
        for (i, letter) in self.inner.iter().enumerate() {
            if letter.is_vowel() {
                start.get_or_insert(i);
            } else if let Some(start) = start.take() {
                nuclei.push((start .. i).into());
            }
        }
        if let Some(start) = start {
            nuclei.push((start .. self.inner.len()).into());
        }
        nuclei
    }

    pub(crate) fn tone(&mut self, tone: Tone) -> bool {
        let nuclei = self.nuclei();
        let Some(first) =
            nuclei.iter().find(|n| self.inner[n.start].tone.is_some()).or_else(|| nuclei.first())
        else {
            return false;
        };
        let last = nuclei.last().unwrap();
        let target = if self.last_tap == Some(tone) { last } else { first };
        self.inner[first.start].tone = None;
        self.inner[target.start].tone = Some(tone);
        self.last_tap = Some(tone);
        true
    }

    pub(crate) fn toggle_dot(&mut self) -> bool {
        self.last_tap = None;
        if let Some(last) = self.nuclei().last() {
            self.inner[last.start].underdot ^= true;
            true
        } else {
            false
        }
    }

    fn bare(&self) -> String {
        self.inner
            .iter()
            .flat_map(|letter| {
                match letter.base {
                    'I' => 'ı',
                    c => c,
                }
                .to_lowercase()
            })
            .collect()
    }

    fn default_tone(&self) -> Option<Tone> {
        if self.suppress_default || self.inner.iter().any(|l| l.tone.is_some() || l.underdot) {
            None
        } else {
            defaults::default_tone(&self.bare())
        }
    }

    pub(crate) fn undo(&mut self) -> bool {
        let undone = if let Some(letter) = self.inner.iter_mut().find(|l| l.tone.is_some()) {
            letter.tone = None;
            true
        } else if let Some(letter) = self.inner.iter_mut().find(|l| l.underdot) {
            letter.underdot = false;
            true
        } else {
            self.default_tone().is_some()
        };
        if !undone {
            return false;
        }
        self.suppress_default = true;
        self.last_tap = None;
        true
    }

    pub(crate) fn render(&self) -> String {
        let default = self.default_tone();
        let first = self.nuclei().first().map(|n| n.start);
        let mut result = String::new();
        for (i, letter) in self.inner.iter().enumerate() {
            let tone = letter.tone.or_else(|| default.filter(|_| first == Some(i)));
            result.push(if tone.is_some() && letter.base == 'ı' { 'i' } else { letter.base });
            if letter.underdot {
                result.push('\u{0323}');
            }
            if let Some(tone) = tone {
                result.push(tone.combining());
            }
        }
        result.nfc().collect()
    }

    pub(crate) fn feed(&mut self, c: char) -> bool {
        match c {
            _ if let Some(tone) = Tone::from_key(c) => self.tone(tone),
            'v' => self.toggle_dot(),
            _ if c.is_ascii_alphabetic() => {
                self.push(c);
                true
            }
            '`' => {
                self.undo();
                true
            }
            _ => {
                self.last_tap = None;
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Letter, Word};

    fn typed(keys: &str) -> String {
        let mut word = Word::default();
        for c in keys.chars() {
            word.feed(c);
        }
        word.render()
    }

    #[test]
    fn tones() {
        let cases = [
            ("ji", "jí"),
            ("Ime", "Íme"),
            ("ji\"`", "jı"),
            ("jiv", "jı̣"),
            ("jiv`", "jı"),
            ("huhu'", "húhu"),
            ("huhu''", "huhú"),
            ("huhu'';", "huhû"),
            ("huv'", "hụ́"),
        ];
        for (keys, expected) in cases {
            assert_eq!(typed(keys), expected, "typed {keys:?}");
        }
    }

    #[test]
    fn undo_without_autotone_fails() {
        assert!(
            !Word {
                inner: vec![Letter::new('b'), Letter::new('a')],
                last_tap: None,
                suppress_default: false
            }
            .undo()
        );
    }
}
