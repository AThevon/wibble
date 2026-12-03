//! Asks the configured brain for real: network, the user's Claude plan
//! or key, and the Keychain may ask. For the owner, by hand, after a
//! change to the brain's prompt: a few questions that once went wrong,
//! each built as the brain builds its own, with what a good answer does
//! and the signs of a bad one. The report goes to the terminal and to a
//! Markdown file.
//!
//! It reads `settings.json` (never writes it) for the engine chosen in
//! Settings › AI › Brain; each case brings its own memory and turns.
//!
//! cargo run --release --example brain_bench -- [--only spoil,stale-note]
//!     [--out report.md]
//! cargo run --example brain_bench -- --list   (the cases, asks nothing)

use wibble::modules::brain::bench;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut only: Vec<String> = Vec::new();
    let mut out = std::env::temp_dir().join("wibble-brain-bench.md");
    let mut at = 0;
    while at < args.len() {
        let value = args.get(at + 1).cloned().unwrap_or_default();
        match args[at].as_str() {
            "--only" => only = value.split(',').map(|id| id.trim().to_string()).collect(),
            "--out" => out = value.into(),
            "--list" => {
                println!("Place sent: {}", wibble::modules::brain::mac_place());
                for case in bench::CASES {
                    println!("{}: {}", case.id, case.about);
                }
                return;
            }
            other => {
                eprintln!("brain_bench: unknown option {other}");
                std::process::exit(2);
            }
        }
        at += 2;
    }
    let path = wibble::prefs::Prefs::default_path().expect("the support folder");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| "{}".into());
    let settings: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let run = bench::run(&settings, &only, &mut |line| {
        let mark = if line.wrong.is_empty() {
            "ok"
        } else {
            "TO READ"
        };
        println!(
            "{:<11} {mark:<8} {:>4.0} s  {}",
            line.id,
            line.seconds,
            line.wrong.join("; ")
        );
    });
    let run = match run {
        Ok(run) => run,
        Err(why) => {
            eprintln!("brain_bench: no brain to ask: {why}");
            std::process::exit(1);
        }
    };
    let report = bench::report(&run);
    match std::fs::write(&out, &report) {
        Ok(()) => println!("\nReport: {}", out.display()),
        Err(why) => {
            eprintln!("brain_bench: the report was not written ({why}):\n");
            println!("{report}");
        }
    }
}
