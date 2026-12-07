//! A small word filter for nicknames. It catches the obvious (profanity and slurs in English
//! and Indonesian, plain or with digits for letters); anything cleverer is left to manual
//! moderation (the "Leaderboard moderation" workflow, docs/DEPLOYMENT.md section 9).
//!
//! Short words are only matched as the whole nickname, so names such as `CLASSIC` or
//! `GRAPE` are not caught by a word hidden inside them. Long words are matched anywhere,
//! which can still refuse an innocent name that contains one (a place name, say); the
//! player then picks another.

/// Blocked anywhere in the nickname. Long and unambiguous enough not to hide inside a
/// normal name.
const ANYWHERE: &[&str] = &[
    // English
    "FUCK", "SHIT", "BITCH", "CUNT", "NIGGER", "NIGGA", "FAGGOT", "RETARD", "WHORE", "PENIS",
    "VAGINA", "HITLER", "RAPIST", "MOLEST", // Indonesian
    "ANJING", "KONTOL", "MEMEK", "NGENTOT", "NGEWE", "BANGSAT", "BAJINGAN", "JEMBUT", "PEPEK",
    "PELACUR", "LONTE", "JANCOK", "JANCUK", "BRENGSEK", "KAMPRET",
];

/// Blocked when they are the whole nickname (after the clean-up in [`core`]).
const WHOLE: &[&str] = &[
    // English
    "ASS", "ARSE", "DICK", "COCK", "PUSSY", "SLUT", "CUM", "SEX", "PORN", "RAPE", "NAZI", "FAG",
    "TWAT", "WANK", "KKK", "PEDO", // Indonesian
    "ASU", "TAI", "TAIK", "TOLOL", "GOBLOK", "BEGO", "BABI", "ANJG", "ANJ", "NJING", "PUKI",
    "COLI", "BOKEP", "SANGE", "IDIOT",
];

/// True when the nickname (already upper-cased) should be refused.
pub fn is_blocked(nickname: &str) -> bool {
    let core = core(nickname);
    WHOLE.contains(&core.as_str()) || ANYWHERE.iter().any(|word| core.contains(word))
}

/// Reads digits used as letters (`4N1NG` is `ANING`), then drops the dashes and the digits
/// that are left, so `DICK-69` and `D1CK` both read `DICK`.
fn core(nickname: &str) -> String {
    nickname
        .chars()
        .filter_map(|c| match c {
            '0' => Some('O'),
            '1' => Some('I'),
            '3' => Some('E'),
            '4' => Some('A'),
            '5' => Some('S'),
            '7' => Some('T'),
            '8' => Some('B'),
            c if c.is_ascii_uppercase() => Some(c),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catches_plain_and_disguised_words() {
        for name in [
            "FUCKER",
            "XXANJINGXX",
            "4NJ1NG",
            "D1CK",
            "DICK-69",
            "TOLOL",
            "KONT0L",
        ] {
            assert!(is_blocked(name), "{name} should be blocked");
        }
    }

    #[test]
    fn leaves_ordinary_names_alone() {
        for name in [
            "LYNX", "GREY-W1", "CLASSIC", "GRAPE", "BASSIST", "SEXTANT", "COCKPIT", "DICKENS",
            "TAIPAN", "BABIES", "ASUKA", "MORRIZ", "CLARA", "TORPEDO", "PEDOMAN",
        ] {
            assert!(!is_blocked(name), "{name} should be allowed");
        }
    }
}
