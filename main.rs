use destro::{
    config::ModelConfig,
    india::scheduled_languages,
    multimodal::{classify_path, ingest_text_file, InputKind},
    tokenizer::ByteTokenizer,
    VERSION,
};
use std::{env, path::Path};

fn help() {
    println!("DESTRO AI {VERSION}
Commands:
  info
  self-test
  languages
  tokenize <text>
  inspect-file <path>
  ingest-text <path>
  help

Note: inspect-file classifies file types. It does not run a vision/audio model.
");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str).unwrap_or("help") {
        "info" => {
            let c = ModelConfig::default();
            println!("DESTRO AI v{VERSION}");
            println!("Target: cross-platform Rust core");
            println!("Model target: decoder-only Transformer");
            println!("Layers: {}, hidden size: {}, heads: {}, context: {}",
                c.layers, c.hidden_size, c.attention_heads, c.context_length);
            println!("Pretrained weights: none");
            println!("Multimodal encoders: adapter interfaces only; not yet implemented");
            println!("Live-data providers: interface only; no provider configured");
        }
        "self-test" => {
            let c = ModelConfig::default();
            if let Err(e) = c.validate() {
                eprintln!("Config validation failed: {e}");
                std::process::exit(1);
            }
            let s = "DESTRO self-test";
            if ByteTokenizer.decode(&ByteTokenizer.encode(s)) != s {
                eprintln!("Tokenizer test failed");
                std::process::exit(1);
            }
            println!("Configuration validation: PASS");
            println!("Tokenizer round-trip: PASS");
            println!("Core smoke test: PASS");
            println!("Run `cargo test` for all unit tests.");
        }
        "languages" => {
            for language in scheduled_languages() {
                println!("{} ({})", language.english_name(), language.native_name());
            }
        }
        "tokenize" => {
            let text = args.get(1..).unwrap_or(&[]).join(" ");
            println!("{:?}", ByteTokenizer.encode(&text));
        }
        "inspect-file" => {
            let Some(path) = args.get(1) else { eprintln!("Missing file path"); std::process::exit(2); };
            let kind = classify_path(path);
            println!("File: {path}");
            println!("Detected kind: {kind:?}");
            match kind {
                InputKind::Text => println!("Text ingestion is available via `ingest-text`."),
                InputKind::Image => println!("Image recognized. Vision encoder/OCR adapter is not implemented in this release."),
                InputKind::Pdf | InputKind::WordDocument | InputKind::Presentation |
                InputKind::Spreadsheet | InputKind::Audio | InputKind::Video =>
                    println!("Format recognized. A dedicated parser/model adapter is still required."),
                InputKind::Json | InputKind::Unknown =>
                    println!("No dedicated parser is included for this format yet."),
            }
        }
        "ingest-text" => {
            let Some(path) = args.get(1) else { eprintln!("Missing file path"); std::process::exit(2); };
            match ingest_text_file(Path::new(path), 20 * 1024 * 1024) {
                Ok(text) => println!("{text}"),
                Err(e) => { eprintln!("Could not ingest text: {e}"); std::process::exit(1); }
            }
        }
        _ => help(),
    }
}
