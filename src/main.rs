//! main.rs — CLI: demo | deck <file.json> | grafico [file] | serve | --version
use ara1887::grafico::grafico_svg;
use ara1887::nucleo::{analyze_input, demo_summary};
use ara1887::web::serve;
use std::process::exit;

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" && i + 1 < raw.len() {
            lang = raw[i + 1].clone();
            i += 2;
        } else {
            args.push(raw[i].clone());
            i += 1;
        }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1887 1.0.0"),
        "demo" => println!("{}", demo_summary(&lang)),
        "deck" => {
            let Some(file) = args.get(1) else {
                eprintln!("usage: ara1887 deck <file.json>");
                exit(2);
            };
            let input = std::fs::read_to_string(file).unwrap_or_else(|e| {
                eprintln!("{e}");
                exit(1);
            });
            match analyze_input(&input) {
                Ok(json) => println!("{json}"),
                Err(e) => {
                    eprintln!("{e}");
                    exit(1);
                }
            }
        }
        "grafico" => {
            let svg = grafico_svg("ARA 1887 Language Phrase Travel Cards");
            match args.get(1) {
                Some(file) => std::fs::write(file, svg).unwrap_or_else(|e| {
                    eprintln!("{e}");
                    exit(1);
                }),
                None => print!("{svg}"),
            }
        }
        "serve" => {
            if let Err(e) = serve() {
                eprintln!("{e}");
                exit(1);
            }
        }
        other => {
            eprintln!("unknown command: {other} (demo|deck|grafico|serve|--version)");
            exit(2);
        }
    }
}
