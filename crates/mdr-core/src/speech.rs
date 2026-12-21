//! Reading aloud with the system's speech service (speech-dispatcher's `spd-say`): its voices,
//! and a guess at a document's language to choose one.

use crate::i18n::Lang;
use std::process::{Command, Stdio};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Voice {
    pub name: String,
    /// Language code, for example `en-gb`.
    pub lang: String,
}

/// Whether `spd-say` can be run.
pub fn available() -> bool {
    Command::new("spd-say")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// The voices for a language (base voices only, not their many variants).
pub fn voices(lang: Lang) -> Vec<Voice> {
    let Ok(out) = Command::new("spd-say")
        .arg("-L")
        .stderr(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    let mut v = parse_voices(&String::from_utf8_lossy(&out.stdout), lang.code());
    v.sort_by(|a, b| a.lang.cmp(&b.lang));
    v
}

fn parse_voices(list: &str, lang: &str) -> Vec<Voice> {
    let sep = regex::Regex::new(r"\s{2,}").expect("valid");
    list.lines()
        .skip(1)
        .filter_map(|l| {
            let cols: Vec<&str> = sep.split(l.trim()).collect();
            if cols.len() < 3 || cols[2] != "none" {
                return None;
            }
            let code = cols[1].to_ascii_lowercase();
            (code == lang || code.starts_with(&format!("{lang}-"))).then(|| Voice {
                name: cols[0].to_string(),
                lang: code,
            })
        })
        .collect()
}

/// English or Spanish, by the share of very common words.
pub fn guess_lang(text: &str) -> Lang {
    const EN: &[&str] = &[
        "the", "and", "of", "to", "is", "in", "that", "it", "with", "for",
    ];
    const ES: &[&str] = &[
        "el", "la", "de", "que", "y", "en", "los", "las", "es", "con", "por", "una",
    ];
    let (mut en, mut es) = (0, 0);
    for w in text.split(|c: char| !c.is_alphabetic()).take(4000) {
        let w = w.to_lowercase();
        en += EN.contains(&w.as_str()) as usize;
        es += ES.contains(&w.as_str()) as usize;
    }
    if es > en { Lang::Es } else { Lang::En }
}

/// The `spd-say` rate (-100 to 100) for a speed (0.5× to 2×).
pub fn rate(speed: f32) -> i32 {
    let speed = speed.clamp(0.5, 2.0);
    if speed >= 1.0 {
        ((speed - 1.0) * 100.0).round() as i32
    } else {
        ((speed - 1.0) * 200.0).round() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_voice_lists() {
        let list = "                     NAME                 LANGUAGE                  VARIANT\n\
                    English (Great Britain)                  en-gb                     none\n\
                    English (Great Britain)+Adam             en-gb                     Adam\n\
                    Spanish (Spain)                          es                        none\n\
                    Estonian                                 et                        none\n";
        let en = parse_voices(list, "en");
        assert_eq!(en.len(), 1);
        assert_eq!(en[0].name, "English (Great Britain)");
        let es = parse_voices(list, "es");
        assert_eq!(
            es.iter().map(|v| v.lang.as_str()).collect::<Vec<_>>(),
            ["es"]
        );
    }

    #[test]
    fn guesses_language_and_rate() {
        assert_eq!(
            guess_lang("The roast and the cup of coffee is in the cup."),
            Lang::En
        );
        assert_eq!(
            guess_lang("El tueste de los granos es la parte que más importa."),
            Lang::Es
        );
        assert_eq!(rate(1.0), 0);
        assert_eq!(rate(2.0), 100);
        assert_eq!(rate(0.5), -100);
    }
}
