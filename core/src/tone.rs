#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    Acute,
    Diaeresis,
    Circumflex,
    Grave,
    Macron,
    Hook,
    Hacek,
    Tilde,
}
impl Tone {
    pub(crate) const fn combining(self) -> char {
        match self {
            Self::Acute => '\u{0301}',
            Self::Diaeresis => '\u{0308}',
            Self::Circumflex => '\u{0302}',
            Self::Grave => '\u{0300}',
            Self::Macron => '\u{0304}',
            Self::Hook => '\u{0309}',
            Self::Hacek => '\u{030c}',
            Self::Tilde => '\u{0303}',
        }
    }

    pub(crate) const fn from_key(c: char) -> Option<Self> {
        match c {
            '\'' => Some(Self::Acute),
            '"' => Some(Self::Diaeresis),
            ';' => Some(Self::Circumflex),
            ':' => Some(Self::Hook),
            '=' => Some(Self::Macron),
            '+' => Some(Self::Grave),
            '^' => Some(Self::Hacek),
            '~' => Some(Self::Tilde),
            _ => None,
        }
    }
}
