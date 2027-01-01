//! I testi del gioco: pochi e corti, in italiano e in inglese (docs/gioco.md).

/// La lingua.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// Italiano.
    Italian,
    /// Inglese.
    English,
}

/// Una scritta fissa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Word {
    Points,
    Seconds,
    Cuts,
    Caught,
    TimeUp,
    Best,
    Record,
    Again,
    Paused,
    #[cfg(not(feature = "full"))]
    Full,
}

impl Word {
    pub const fn text(self, language: Language) -> &'static str {
        let [italian, english] = match self {
            Self::Points => ["punti", "points"],
            Self::Seconds => ["secondi", "seconds"],
            Self::Cuts => ["tagli", "cuts"],
            Self::Caught => ["Preso!", "Caught!"],
            Self::TimeUp => ["Tempo!", "Time's up!"],
            Self::Best => ["Record", "Best"],
            Self::Record => ["Nuovo record!", "New record!"],
            Self::Again => ["Ancora?", "Again?"],
            Self::Paused => ["Pausa", "Paused"],
            #[cfg(not(feature = "full"))]
            Self::Full => ["Altri mondi in Zakix completo", "More worlds in the full Zakix"],
        };
        match language {
            Language::Italian => italian,
            Language::English => english,
        }
    }
}

/// La regola di ogni mondo, in una riga: si legge prima del primo taglio.
const TIPS: &[[&str; 2]] = &[
    ["Carta: taglia, e non farti toccare", "Paper: cut, and don't get touched"],
    ["Legno: la lama corre lungo le venature", "Wood: the blade runs along the grain"],
    #[cfg(feature = "full")]
    ["Erba: si ferma, trema, poi scatta", "Grass: it waits, shakes, then dashes"],
    #[cfg(feature = "full")]
    ["Vuoto: esce da un anello, torna dall'altro", "Void: out of one ring, back from the other"],
];

pub const fn tip(world: usize, language: Language) -> &'static str {
    TIPS[world][language as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font::TEXT;

    #[test]
    fn given_every_text_then_the_font_has_its_letters() {
        for language in [Language::Italian, Language::English] {
            let words = [
                Word::Points,
                Word::Seconds,
                Word::Cuts,
                Word::Caught,
                Word::TimeUp,
                Word::Best,
                Word::Record,
                Word::Again,
                Word::Paused,
                #[cfg(not(feature = "full"))]
                Word::Full,
            ]
            .map(|word| word.text(language));
            let tips = (0..TIPS.len()).map(|world| tip(world, language));
            for text in words.into_iter().chain(tips) {
                assert_ne!(text, "");
                assert!(text.chars().all(|letter| letter == ' ' || TEXT.contains(letter)), "{text}");
            }
        }
        assert_eq!(Word::Caught.text(Language::Italian), "Preso!");
        assert!(tip(1, Language::English).starts_with("Wood"));
    }

    #[test]
    fn given_every_world_then_it_has_its_tip() {
        assert_eq!(TIPS.len(), zakix_core::game::WORLDS.len());
    }
}
