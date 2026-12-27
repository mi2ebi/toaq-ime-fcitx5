use crate::{tone::Tone, word::Word};

#[derive(Default)]
pub(crate) struct Composer {
    current: Word,
    previous: Option<(
        Word,
        String, // spaces
    )>,
    escape: bool,
}
impl Composer {
    pub(crate) fn preedit(&self) -> String {
        let mut text = String::new();
        if let Some((word, spaces)) = &self.previous {
            text.push_str(&word.render());
            text.push_str(spaces);
        }
        text.push_str(&self.current.render());
        text
    }

    fn commit(&mut self) -> String {
        let text = self.preedit();
        self.current = Word::default();
        self.previous = None;
        text
    }

    fn space(&mut self) -> (bool, String) {
        if !self.current.is_empty() {
            self.current.feed(' ');
            self.previous = Some((std::mem::take(&mut self.current), " ".into()));
            return (true, String::new());
        }
        if let Some((_, spaces)) = &mut self.previous {
            spaces.push(' ');
            (true, String::new())
        } else {
            (false, self.commit())
        }
    }

    pub(crate) fn feed(&mut self, c: char) -> (bool, String) {
        if self.escape {
            self.escape = false;
            if c == ' ' {
                if !self.current.is_empty() {
                    self.current.suppress_default();
                } else if let Some((word, _)) = &mut self.previous {
                    word.suppress_default();
                }
                return self.space();
            }
            if c.is_ascii_alphabetic() {
                let text = if self.current.is_empty() { self.commit() } else { String::new() };
                self.current.push_literal(c);
                return (true, text);
            }
            if !self.current.is_empty() {
                self.current.suppress_default();
            }
            return (false, self.commit());
        }
        if c == '\\' {
            self.escape = true;
            return (true, String::new());
        }
        if Tone::from_key(c).is_some() || c == '`' {
            let consumed = if !self.current.is_empty() {
                self.current.feed(c)
            } else if let Some((word, _)) = &mut self.previous {
                word.feed(c)
            } else {
                false
            };
            return if consumed { (true, String::new()) } else { (false, self.commit()) };
        }
        if c == 'v' {
            let consumed = !self.current.is_empty() && self.current.feed(c);
            return if consumed { (true, String::new()) } else { (false, self.commit()) };
        }
        if c == ' ' {
            return self.space();
        }
        let quote = match c {
            '[' => Some('«'),
            ']' => Some('»'),
            '{' => Some('‹'),
            '}' => Some('›'),
            _ => None,
        };
        if let Some(quote) = quote {
            let mut text = self.commit();
            text.push(quote);
            return (true, text);
        }
        if c.is_ascii_alphabetic() {
            let text = if self.current.is_empty() { self.commit() } else { String::new() };
            self.current.push(c);
            return (true, text);
        }
        (false, self.commit())
    }

    pub(crate) fn backspace(&mut self) -> bool {
        if self.escape {
            self.escape = false;
            return true;
        }
        if !self.current.is_empty() {
            return self.current.backspace();
        }
        let Some((_, spaces)) = &mut self.previous else {
            return false;
        };
        spaces.pop();
        if spaces.is_empty() {
            self.current = self.previous.take().map_or_default(|(word, _)| word);
        }
        true
    }

    pub(crate) fn flush(&mut self) -> String {
        self.escape = false;
        self.commit()
    }
}

#[cfg(test)]
mod tests {
    use super::Composer;

    fn displayed(keys: &str) -> String {
        let mut composer = Composer::default();
        let mut text = String::new();
        for c in keys.chars() {
            let (consumed, committed) = composer.feed(c);
            text.push_str(&committed);
            if !consumed {
                text.push(c);
            }
        }
        text.push_str(&composer.preedit());
        text
    }

    #[test]
    fn tones_and_boundaries() {
        let cases = [
            ("ji", "jí"),
            ("Ime", "Íme"),
            ("ji\"`", "jı"),
            ("ji\\ ", "jı "),
            ("ji\\x", "jıx"),
            ("ji\\[", "jı["),
            ("h'", "h'"),
            ("h '", "h '"),
            ("huhu'", "húhu"),
            ("huhu' '", "húhu "),
            ("\\[ji", "[jí"),
            ("ji \\[", "jí ["),
            ("n\\i", "ni"),
        ];
        for (keys, expected) in cases {
            assert_eq!(displayed(keys), expected, "typed {keys:?}");
        }
    }

    #[test]
    fn backspace() {
        let mut composer = Composer::default();
        composer.feed('j');
        composer.feed('i');
        assert_eq!(composer.preedit(), "jí");
        assert!(composer.backspace());
        assert_eq!(composer.preedit(), "j");
        assert!(composer.backspace());
        assert_eq!(composer.preedit(), "");
        assert!(!composer.backspace());
    }

    #[test]
    fn backspace_spaces() {
        let mut composer = Composer::default();
        for c in "ji ".chars() {
            composer.feed(c);
        }
        assert_eq!(composer.preedit(), "jí ");
        assert!(composer.backspace());
        assert_eq!(composer.preedit(), "jí");
        composer.feed('q');
        assert_eq!(composer.preedit(), "jıq");
    }
}
