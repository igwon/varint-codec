//! Command parsing and output formatting for the `varint` binary.

use std::fmt;

use crate::codec::{decode_all, encode_into, DecodeError};

/// Text printed by `varint help` and after a usage error.
pub const USAGE: &str = "varint - encode and decode unsigned LEB128 varints\n\nusage:\n  varint encode <number>...\n  varint decode <hex-bytes>\n\nexamples:\n  varint encode 300\n  varint decode ac02\n";

/// Exit statuses used by the binary.
pub mod exit {
    /// Command finished and printed a result.
    pub const OK: u8 = 0;
    /// Input could not be parsed or decoded.
    pub const BAD_INPUT: u8 = 1;
    /// Command line was missing or unknown.
    pub const BAD_USAGE: u8 = 2;
}

/// Problems surfaced by [`run`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    /// The command or its arguments were not understood.
    Usage(String),
    /// A decimal argument was not a `u64`.
    BadNumber(String),
    /// A byte string was not valid hex.
    BadHex(String),
    /// The byte string did not decode cleanly.
    Decode(DecodeError),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::Usage(message) => write!(f, "{}", message),
            CliError::BadNumber(text) => write!(f, "not a u64: {}", text),
            CliError::BadHex(message) => write!(f, "bad hex: {}", message),
            CliError::Decode(error) => write!(f, "{}", error),
        }
    }
}

/// Render bytes as lowercase hex separated by single spaces.
pub fn format_hex(bytes: &[u8]) -> String {
    let parts: Vec<String> = bytes.iter().map(|byte| format!("{:02x}", byte)).collect();
    parts.join(" ")
}

/// Parse a hex byte string, ignoring spaces and underscores.
pub fn parse_hex(text: &str) -> Result<Vec<u8>, CliError> {
    let digits: Vec<u8> = text
        .bytes()
        .filter(|byte| !byte.is_ascii_whitespace() && *byte != b'_')
        .collect();
    if digits.is_empty() {
        return Err(CliError::BadHex("empty byte string".to_string()));
    }
    if digits.len() % 2 != 0 {
        return Err(CliError::BadHex(format!("odd digit count: {}", digits.len())));
    }
    let mut out = Vec::with_capacity(digits.len() / 2);
    for pair in digits.chunks(2) {
        let high = hex_digit(pair[0])?;
        let low = hex_digit(pair[1])?;
        out.push((high << 4) | low);
    }
    Ok(out)
}

fn hex_digit(byte: u8) -> Result<u8, CliError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        other => Err(CliError::BadHex(format!("not a hex digit: {}", other as char))),
    }
}

/// Execute one command and return the text to print on success.
pub fn run(args: &[String]) -> Result<String, CliError> {
    let (command, rest) = match args.split_first() {
        Some(parts) => (parts.0.as_str(), parts.1),
        None => return Err(CliError::Usage("missing command".to_string())),
    };
    match command {
        "encode" => {
            if rest.is_empty() {
                return Err(CliError::Usage("encode needs at least one number".to_string()));
            }
            let mut out = Vec::new();
            for item in rest {
                let value = item
                    .parse::<u64>()
                    .map_err(|_| CliError::BadNumber(item.clone()))?;
                encode_into(value, &mut out);
            }
            Ok(format_hex(&out))
        }
        "decode" => {
            if rest.is_empty() {
                return Err(CliError::Usage("decode needs a hex byte string".to_string()));
            }
            let bytes = parse_hex(&rest.join(""))?;
            let values = decode_all(&bytes).map_err(CliError::Decode)?;
            let rendered: Vec<String> = values.iter().map(|value| value.to_string()).collect();
            Ok(rendered.join(" "))
        }
        "help" | "--help" | "-h" => Ok(USAGE.trim_end().to_string()),
        other => Err(CliError::Usage(format!("unknown command: {}", other))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn encodes_single_value_as_hex() {
        assert_eq!(run(&args(&["encode", "300"])).unwrap(), "ac 02");
    }

    #[test]
    fn encodes_several_values_in_one_call() {
        let line = run(&args(&["encode", "0", "1", "127", "128", "300"])).unwrap();
        assert_eq!(line, "00 01 7f 80 01 ac 02");
    }

    #[test]
    fn decodes_hex_back_to_decimal() {
        assert_eq!(run(&args(&["decode", "ac", "02"])).unwrap(), "300");
    }

    #[test]
    fn accepts_underscore_separators() {
        assert_eq!(parse_hex("ac_02").unwrap(), vec![0xac, 0x02]);
    }

    #[test]
    fn rejects_odd_digit_counts() {
        assert!(matches!(parse_hex("abc"), Err(CliError::BadHex(_))));
    }

    #[test]
    fn rejects_unknown_commands() {
        assert!(matches!(run(&args(&["compress"])), Err(CliError::Usage(_))));
    }
}
