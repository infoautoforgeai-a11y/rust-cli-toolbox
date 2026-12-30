use std::{env, process};

fn usage() {
    eprintln!("rust-cli-toolbox <command> [value]\n\nCommands:\n  slug <text>       Convert text to a URL-friendly slug\n  count <text>      Count words and characters\n  hex <text>        Encode UTF-8 text as hexadecimal\n  unhex <hex>       Decode hexadecimal UTF-8 text");
}

fn slug(input: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in input.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            dash = false;
        } else if !out.is_empty() && !dash {
            out.push('-');
            dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

fn encode_hex(input: &str) -> String {
    input.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

fn decode_hex(input: &str) -> Result<String, String> {
    if input.len() % 2 != 0 { return Err("hex input must contain an even number of digits".into()); }
    let bytes = (0..input.len()).step_by(2).map(|i| u8::from_str_radix(&input[i..i+2], 16).map_err(|_| format!("invalid hex pair at byte {}", i / 2))).collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes).map_err(|e| format!("decoded bytes are not UTF-8: {e}"))
}

fn run(args: &[String]) -> Result<(), String> {
    if args.len() < 3 { usage(); return Err("missing command or value".into()); }
    let value = args[2..].join(" ");
    match args[1].as_str() {
        "slug" => println!("{}", slug(&value)),
        "count" => println!("words: {}\ncharacters: {}\nbytes: {}", value.split_whitespace().count(), value.chars().count(), value.len()),
        "hex" => println!("{}", encode_hex(&value)),
        "unhex" => println!("{}", decode_hex(&value)?),
        other => { usage(); return Err(format!("unknown command: {other}")); }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if let Err(err) = run(&args) { eprintln!("error: {err}"); process::exit(2); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn slug_normalizes_spaces_and_punctuation() { assert_eq!(slug("Hello, Rust World!"), "hello-rust-world"); }
    #[test] fn hex_round_trip() { let s = "Rust 🦀"; assert_eq!(decode_hex(&encode_hex(s)).unwrap(), s); }
    #[test] fn rejects_odd_hex() { assert!(decode_hex("abc").is_err()); }
}
