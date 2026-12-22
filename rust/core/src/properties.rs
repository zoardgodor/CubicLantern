use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub fn decode_escapes(input: &str) -> String {
    let chars = input.chars().collect::<Vec<_>>();
    let mut units = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '\\' {
            let mut buffer = [0; 2];
            units.extend_from_slice(chars[i].encode_utf16(&mut buffer));
            i += 1;
            continue;
        }
        i += 1;
        if i >= chars.len() {
            units.push('\\' as u16);
            break;
        }
        if chars[i] == 'u' && i + 4 < chars.len() {
            let hex = chars[i + 1..i + 5].iter().collect::<String>();
            if let Ok(code) = u16::from_str_radix(&hex, 16) {
                units.push(code);
                i += 5;
                continue;
            }
        }
        let mut buffer = [0; 2];
        units.extend_from_slice(chars[i].encode_utf16(&mut buffer));
        i += 1;
    }
    String::from_utf16_lossy(&units)
}

pub fn encode_escapes(input: &str) -> String {
    let mut output = String::new();
    for ch in input.chars() {
        if ch == '\\' {
            output.push_str("\\\\");
        } else if !ch.is_ascii() {
            let mut buffer = [0; 2];
            for unit in ch.encode_utf16(&mut buffer) {
                output.push_str(&format!("\\u{unit:04x}"));
            }
        } else {
            output.push(ch);
        }
    }
    output
}

pub fn read(path: &Path, decode: bool) -> Result<BTreeMap<String, String>, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(format!("Reading {}: {error}", path.display())),
    };
    let mut properties = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let value = value.trim();
            properties.insert(
                key.trim().to_owned(),
                if decode {
                    decode_escapes(value)
                } else {
                    value.to_owned()
                },
            );
        }
    }
    Ok(properties)
}

pub fn write(path: &Path, values: &BTreeMap<String, String>, encode: bool) -> Result<(), String> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut written = std::collections::HashSet::new();
    let mut lines = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() && !trimmed.starts_with('#') {
            if let Some((key, _)) = trimmed.split_once('=') {
                let key = key.trim();
                if let Some(value) = values.get(key) {
                    let value = if encode {
                        encode_escapes(value)
                    } else {
                        value.clone()
                    };
                    lines.push(format!("{key}={value}"));
                    written.insert(key.to_owned());
                    continue;
                }
            }
        }
        lines.push(line.to_owned());
    }
    for (key, value) in values {
        if !written.contains(key) {
            lines.push(format!(
                "{key}={}",
                if encode {
                    encode_escapes(value)
                } else {
                    value.clone()
                }
            ));
        }
    }
    lines.push(String::new());
    fs::write(path, lines.join("\n")).map_err(|e| format!("Writing {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_unicode_properties() {
        let value = "Árvíztűrő tükörfúrógép 😀";
        assert_eq!(decode_escapes(&encode_escapes(value)), value);
    }

    #[test]
    fn decodes_java_properties_escapes() {
        assert_eq!(decode_escapes(r"line\nvalue\u00e9"), "linenvalueé");
    }
}
