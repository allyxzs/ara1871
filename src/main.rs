use std::process::ExitCode;
use ara1871::grafico::grafico_svg;
use ara1871::json::values_from_json;
use ara1871::nucleo::{analysis_json, analyze, demo_text, FIELDS};
use ara1871::web::serve;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => { println!("ara1871 1.0.0"); ExitCode::SUCCESS }
        "demo" => { println!("{}", demo_text()); ExitCode::SUCCESS }
        "grafico" => {
            let svg = grafico_svg();
            if let Some(path) = args.get(2) {
                match std::fs::write(path, svg) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(e) => { eprintln!("error: {}", e); ExitCode::FAILURE }
                }
            } else { print!("{}", svg); ExitCode::SUCCESS }
        }
        "serve" => match serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => { eprintln!("error: {}", e); ExitCode::FAILURE }
        },
        "inspect" => {
            let Some(path) = args.get(2) else {
                eprintln!("usage: ara1871 inspect <file.json>");
                return ExitCode::from(2);
            };
            let body = match std::fs::read_to_string(path) {
                Ok(b) => b,
                Err(e) => { eprintln!("error: {}", e); return ExitCode::FAILURE; }
            };
            let keys: Vec<&str> = FIELDS.iter().map(|f| f.key).collect();
            match values_from_json(&body, &keys).and_then(|v| analyze(&v)) {
                Ok(r) => { println!("{}", analysis_json(&r)); ExitCode::SUCCESS }
                Err(e) => { eprintln!("error: {}", e); ExitCode::FAILURE }
            }
        }
        _ => {
            eprintln!("usage: ara1871 [demo|inspect <file.json>|grafico [path]|serve|--version]");
            ExitCode::from(2)
        }
    }
}
