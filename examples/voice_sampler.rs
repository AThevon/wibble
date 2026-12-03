//! Asks the configured brain for real: network, and the Keychain may ask.
//! For the owner, by hand, to hear the kinds' voices side by side: each
//! of the eight reference situations asked of each kind, as the brain asks
//! (its system prompt, less its own line for that situation, the
//! situation's readings fenced as data), printed under that kind's
//! reference line.
//!
//! It reads `settings.json` (never writes it) for the engine chosen in
//! Settings › AI › Brain.
//!
//! cargo run --example voice_sampler -- [--kinds jelly,melow]
//!     [--address tu|vous] [--flair discreet|marked] [--lang fr|en]
//!     [--situations S1,S3]

use wibble::i18n::{Address, Lang};
use wibble::modules::brain::Flair;
use wibble::modules::brain::sampler::{self, Asked};
use wibble::modules::brain::voice::{self, SITUATIONS};

/// What the command line asks for.
struct Wanted {
    kinds: Vec<String>,
    address: Address,
    flair: Flair,
    lang: Lang,
    situations: Vec<String>,
}

fn wanted() -> Result<Wanted, String> {
    let mut wanted = Wanted {
        kinds: voice::ALL.iter().map(|v| v.kind.to_string()).collect(),
        address: Address::Tu,
        flair: Flair::Marked,
        lang: Lang::Fr,
        situations: SITUATIONS.iter().map(|s| s.id.to_string()).collect(),
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut at = 0;
    while at < args.len() {
        let value = args.get(at + 1).cloned().unwrap_or_default();
        let list = || value.split(',').map(|v| v.trim().to_string()).collect();
        match args[at].as_str() {
            "--kinds" => wanted.kinds = list(),
            "--situations" => wanted.situations = list(),
            "--address" => {
                wanted.address = Address::from_code(&value).ok_or("--address tu or vous")?;
            }
            "--lang" => wanted.lang = Lang::from_code(&value).ok_or("--lang fr or en")?,
            "--flair" => {
                wanted.flair = match value.as_str() {
                    "discreet" => Flair::Discreet,
                    "marked" => Flair::Marked,
                    _ => return Err("--flair discreet or marked".into()),
                }
            }
            other => return Err(format!("unknown option {other}")),
        }
        at += 2;
    }
    Ok(wanted)
}

fn main() {
    let wanted = match wanted() {
        Ok(wanted) => wanted,
        Err(why) => {
            eprintln!("voice_sampler: {why}");
            std::process::exit(2);
        }
    };
    let path = wibble::prefs::Prefs::default_path().expect("the support folder");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| "{}".into());
    let settings: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let engine = match sampler::engine(&settings) {
        Ok(engine) => engine,
        Err(why) => {
            eprintln!("voice_sampler: no brain to ask: {why}");
            std::process::exit(1);
        }
    };
    let french = wanted.lang == Lang::Fr;
    for situation in SITUATIONS
        .iter()
        .filter(|s| wanted.situations.iter().any(|id| id == s.id))
    {
        let (question, context) = if french {
            (situation.question, situation.context)
        } else {
            (situation.question_en, situation.context_en)
        };
        println!("== {} \u{ab}{question}\u{bb} ({context})", situation.id);
        for kind in &wanted.kinds {
            let voice = voice::of(kind);
            let reference = voice
                .line(situation.id)
                .map(|line| match (french, wanted.address) {
                    (false, _) => line.en,
                    (true, Address::Tu) => line.tu,
                    (true, Address::Vous) => line.vous,
                });
            println!("-- {}", voice.kind);
            println!("   reference: {}", reference.unwrap_or("-"));
            let asked = Asked {
                kind: voice.kind,
                lang: wanted.lang,
                address: wanted.address,
                flair: wanted.flair,
                question,
                context,
            };
            match sampler::ask(engine.as_ref(), &asked) {
                Ok(answer) => println!("   answer:    {answer}"),
                Err(why) => println!("   (no answer: {why})"),
            }
        }
        println!();
    }
}
