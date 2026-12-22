//! Reading aloud with the system's own voices, offline: speech-dispatcher (`spd-say`) on Linux,
//! the Windows speech service (through PowerShell) and `say` on macOS. Also a guess at a document's
//! language, to choose a voice.

use crate::i18n::Lang;
use std::process::{Command, Stdio};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Voice {
    pub name: String,
    /// Language code, for example `en-gb`.
    pub lang: String,
}

/// A program that speaks one sentence and exits when done, and the text to give it on its
/// standard input (when the text is not an argument).
pub struct Utterance {
    pub command: Command,
    pub stdin: Option<String>,
}

/// Runs PowerShell without a window.
#[cfg(windows)]
fn powershell(script: &str) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut c = Command::new("powershell");
    c.args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW);
    c
}

/// Whether the system can speak.
pub fn available() -> bool {
    if cfg!(windows) {
        // The speech service is part of Windows; PowerShell starts it.
        return true;
    }
    let (program, arg) = if cfg!(target_os = "macos") {
        ("say", "-v")
    } else {
        ("spd-say", "--version")
    };
    let mut c = Command::new(program);
    if cfg!(target_os = "macos") {
        c.arg(arg).arg("?");
    } else {
        c.arg(arg);
    }
    c.stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// The voices for a language (on Linux, the base voices only, not their many variants).
pub fn voices(lang: Lang) -> Vec<Voice> {
    let code = lang.code();
    #[cfg(windows)]
    let out = powershell(
        "Add-Type -AssemblyName System.Speech; \
         (New-Object System.Speech.Synthesis.SpeechSynthesizer).GetInstalledVoices() | \
         ForEach-Object { $_.VoiceInfo.Name + '|' + $_.VoiceInfo.Culture.Name }",
    )
    .stderr(Stdio::null())
    .output();
    #[cfg(not(windows))]
    let out = if cfg!(target_os = "macos") {
        Command::new("say")
            .args(["-v", "?"])
            .stderr(Stdio::null())
            .output()
    } else {
        Command::new("spd-say")
            .arg("-L")
            .stderr(Stdio::null())
            .output()
    };
    let Ok(out) = out else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut v = if cfg!(windows) {
        parse_windows_voices(&text, code)
    } else if cfg!(target_os = "macos") {
        parse_mac_voices(&text, code)
    } else {
        parse_voices(&text, code)
    };
    v.sort_by(|a, b| a.lang.cmp(&b.lang).then(a.name.cmp(&b.name)));
    v
}

fn matches_lang(code: &str, lang: &str) -> bool {
    let code = code.to_ascii_lowercase().replace('_', "-");
    code == lang || code.starts_with(&format!("{lang}-"))
}

/// `spd-say -L`: name, language and variant in columns.
fn parse_voices(list: &str, lang: &str) -> Vec<Voice> {
    let sep = regex::Regex::new(r"\s{2,}").expect("valid");
    list.lines()
        .skip(1)
        .filter_map(|l| {
            let cols: Vec<&str> = sep.split(l.trim()).collect();
            if cols.len() < 3 || cols[2] != "none" || !matches_lang(cols[1], lang) {
                return None;
            }
            Some(Voice {
                name: cols[0].to_string(),
                lang: cols[1].to_ascii_lowercase(),
            })
        })
        .collect()
}

/// `say -v ?`: "Name   en_US    # sample sentence".
fn parse_mac_voices(list: &str, lang: &str) -> Vec<Voice> {
    let re = regex::Regex::new(r"^(.+?)\s+([a-z]{2,3}[_-][A-Za-z0-9]+)\s+#").expect("valid");
    list.lines()
        .filter_map(|l| {
            let c = re.captures(l)?;
            matches_lang(&c[2], lang).then(|| Voice {
                name: c[1].trim().to_string(),
                lang: c[2].to_ascii_lowercase().replace('_', "-"),
            })
        })
        .collect()
}

/// The PowerShell listing: "Name|en-US".
fn parse_windows_voices(list: &str, lang: &str) -> Vec<Voice> {
    list.lines()
        .filter_map(|l| {
            let (name, culture) = l.trim().split_once('|')?;
            matches_lang(culture, lang).then(|| Voice {
                name: name.to_string(),
                lang: culture.to_ascii_lowercase(),
            })
        })
        .collect()
}

/// The program that speaks `text`.
pub fn utterance(text: &str, lang: Lang, speed: f32, voice: Option<&str>) -> Utterance {
    let speed = speed.clamp(0.5, 2.0);
    #[cfg(windows)]
    {
        // The text goes through standard input, so it needs no quoting.
        let quote = |s: &str| s.replace('\'', "''");
        let pick = match voice {
            Some(v) => format!("try {{ $s.SelectVoice('{}') }} catch {{}}; ", quote(v)),
            None => format!(
                "try {{ $s.SelectVoiceByHints('NotSet', 'NotSet', 0, [Globalization.CultureInfo]'{}') }} catch {{}}; ",
                lang.code()
            ),
        };
        let script = format!(
            "[Console]::InputEncoding = [Text.Encoding]::UTF8; Add-Type -AssemblyName System.Speech; \
             $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.Rate = {}; {pick}\
             $s.Speak([Console]::In.ReadToEnd())",
            sapi_rate(speed)
        );
        Utterance {
            command: powershell(&script),
            stdin: Some(text.to_string()),
        }
    }
    #[cfg(not(windows))]
    {
        if cfg!(target_os = "macos") {
            // Without a message, `say` reads its standard input.
            let mut c = Command::new("say");
            c.arg("-r")
                .arg(((175.0 * speed).round() as u32).to_string());
            if let Some(v) = voice {
                c.arg("-v").arg(v);
            }
            return Utterance {
                command: c,
                stdin: Some(text.to_string()),
            };
        }
        let mut c = Command::new("spd-say");
        c.arg("-w")
            .arg("-r")
            .arg(rate(speed).to_string())
            .arg("-l")
            .arg(lang.code());
        if let Some(v) = voice {
            c.arg("-y").arg(v);
        }
        c.arg("--").arg(text);
        Utterance {
            command: c,
            stdin: None,
        }
    }
}

/// Silences whatever the speech service is still saying (stopping the program is not enough for
/// speech-dispatcher, which speaks in its own process).
pub fn cancel() {
    if !cfg!(windows) && !cfg!(target_os = "macos") {
        let _ = Command::new("spd-say")
            .arg("-C")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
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

/// The Windows speech rate (-10 to 10) for a speed.
pub fn sapi_rate(speed: f32) -> i32 {
    rate(speed) / 10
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
        let mac = "Alex                en_US    # Most people recognize me by my voice.\n\
                   Mónica              es_ES    # Hola, me llamo Mónica.\n\
                   Eddy (Spanish (Mexico)) es_MX    # Hola.\n";
        let es = parse_mac_voices(mac, "es");
        assert_eq!(es.len(), 2);
        assert_eq!(es[0].name, "Mónica");
        assert_eq!(es[1].lang, "es-mx");
        let win = "Microsoft David Desktop|en-US\r\nMicrosoft Helena Desktop|es-ES\r\n";
        assert_eq!(
            parse_windows_voices(win, "es")[0].name,
            "Microsoft Helena Desktop"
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
        assert_eq!((sapi_rate(2.0), sapi_rate(0.5)), (10, -10));
    }
}
