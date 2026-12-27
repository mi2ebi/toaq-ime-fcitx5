use crate::tone::Tone::{self, Acute, Circumflex, Diaeresis};

// only targets toaq delta
pub(crate) fn default_tone(word: &str) -> Option<Tone> {
    #[allow(clippy::match_same_arms, reason = "grouping")]
    match word {
        // pronouns
        "jı" | "suq" | "nhao" | "ama" | "ıme" | "umo" | "suna" | "suho" | "nhana" | "aq"
        | "cheq" | "ha" | "hoa" | "ho" | "maq" | "hoq" | "ta" | "aꝡa" | "kom" | "re" | "co" => {
            Some(Acute)
        }
        // determiners
        "sa" | "tu" | "sıa" | "hı" | "baq" | "tuq" | "tutu" | "tum" | "ke" | "hu" | "ja" | "lo"
        | "nı" | "zoq" | "nanı" | "nenı" | "nıjuı" | "nıjao" | "kaga" | "meuq" => Some(Acute),
        // focus markers
        "ku" | "beı" | "mao" | "to" | "juaq" | "zeı" | "deum" | "joao" | "shuq" | "keao"
        | "seu" | "cuom" | "neuq" => Some(Acute),
        // conjunctions
        "ru" | "ra" | "rı" | "ro" | "roı" | "keo" | "tıu" | "rubu" | "robu" | "chabu" => {
            Some(Acute)
        }
        // other :d2: things
        "moq" | "hoı" | "mo" | "shu" | "mı" => Some(Acute),
        // :d3:. complementizers aren't here because a lot of them can also be
        // :d1: and some people like using :d2: on them
        "na" | "bı" | "go" | "ju" | "ꝡe" | "kıo" | "ıe" => Some(Diaeresis),
        // adjunct heads
        "ıuq" | "lu" | "oq" | "ıaı" | "nuao" | "cham" | "sum" | "suom" | "zuam" | "cıam"
        | "chuam" => Some(Circumflex),
        // the end
        _ => None,
    }
}
