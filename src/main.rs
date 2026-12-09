//! Renders every theme file from palette.toml. Run `cargo run` from anywhere in the repository.
//!
//! `lua/bavella/palette.lua` is written from the palette itself. Every file under `templates/` is
//! copied to the same path at the repository root, with each `{{name}}` replaced by its color:
//! `{{bg}}`, `{{ansi.red}}`, or `{{bg|nscolor:0.8}}` for a Terminal.app color archive.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Color name ("bg", "ansi.red") to lowercase "#rrggbb".
type Palette = BTreeMap<String, String>;

/// Terminal color order: index 0 to 15.
const ANSI: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "bright_black",
    "bright_red",
    "bright_green",
    "bright_yellow",
    "bright_blue",
    "bright_magenta",
    "bright_cyan",
    "bright_white",
];

fn main() {
    if let Err(error) = run(Path::new(env!("CARGO_MANIFEST_DIR"))) {
        eprintln!("bavella: {error}");
        std::process::exit(1);
    }
}

fn run(root: &Path) -> Result<(), String> {
    let palette = load(&read(&root.join("palette.toml"))?)?;
    write(root, "lua/bavella/palette.lua", &lua_palette(&palette))?;

    let templates = root.join("templates");
    for path in files(&templates)? {
        let relative = path.strip_prefix(&templates).expect("walked from templates/");
        let text = render(&read(&path)?, &palette).map_err(|e| format!("{}: {e}", path.display()))?;
        write(root, &relative.to_string_lossy(), &text)?;
    }
    Ok(())
}

/// Parses palette.toml: hex colors and references to [colors] entries, all 16 ANSI colors required.
fn load(text: &str) -> Result<Palette, String> {
    let table: toml::Table = text.parse().map_err(|e| format!("palette.toml: {e}"))?;
    let mut raw = BTreeMap::new();
    for (section, entries) in &table {
        let prefix = match section.as_str() {
            "colors" => "",
            "ansi" => "ansi.",
            _ => return Err(format!("palette.toml: unknown section [{section}]")),
        };
        let entries = entries.as_table().ok_or(format!("palette.toml: [{section}] is not a table"))?;
        for (name, value) in entries {
            let value = value.as_str().ok_or(format!("palette.toml: {section}.{name} is not a string"))?;
            raw.insert(format!("{prefix}{name}"), value.to_owned());
        }
    }

    let mut palette = Palette::new();
    for (name, value) in &raw {
        palette.insert(name.clone(), resolve(name, value, &raw)?);
    }
    if let Some(missing) = ANSI.iter().find(|color| !palette.contains_key(&format!("ansi.{color}"))) {
        return Err(format!("palette.toml: [ansi] has no {missing}"));
    }
    Ok(palette)
}

/// Follows references to [colors] entries down to a hex color.
fn resolve(name: &str, value: &str, raw: &BTreeMap<String, String>) -> Result<String, String> {
    let mut value = value;
    // more hops than colors means a cycle
    for _ in 0..=raw.len() {
        if let Some(digits) = value.strip_prefix('#') {
            let valid = digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit());
            return if valid {
                Ok(value.to_ascii_lowercase())
            } else {
                Err(format!("palette.toml: {name} = \"{value}\" is not a #rrggbb color"))
            };
        }
        value = raw.get(value).ok_or(format!("palette.toml: {name} names no color \"{value}\""))?;
    }
    Err(format!("palette.toml: {name} is part of a reference cycle"))
}

/// Replaces each `{{name}}` or `{{name|filter}}` with the color.
fn render(template: &str, palette: &Palette) -> Result<String, String> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let end = rest[start..].find("}}").ok_or("unclosed {{")? + start;
        let inner = rest[start + 2..end].trim();
        let (name, filter) = match inner.split_once('|') {
            Some((name, filter)) => (name.trim(), Some(filter.trim())),
            None => (inner, None),
        };
        let hex = palette.get(name).ok_or(format!("unknown color {{{{{name}}}}}"))?;
        match filter {
            None => out.push_str(hex),
            Some(filter) => match filter.split_once(':').unwrap_or((filter, "1")) {
                ("nscolor", alpha) => out.push_str(&nscolor(hex, alpha)),
                _ => return Err(format!("unknown filter \"{filter}\" on {name}")),
            },
        }
        rest = &rest[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Base64 of a keyed archive of an sRGB NSColor, the format of every color in a .terminal profile.
/// An sRGB space named by its NSID decodes exactly, without the ICC data Terminal.app itself writes.
fn nscolor(hex: &str, alpha: &str) -> String {
    let channel = |i: usize| f64::from(u8::from_str_radix(&hex[i..i + 2], 16).expect("validated hex")) / 255.0;
    let components = format!("{:.10} {:.10} {:.10} {alpha}", channel(1), channel(3), channel(5));
    let archive = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>$archiver</key><string>NSKeyedArchiver</string>
<key>$objects</key><array>
<string>$null</string>
<dict><key>$class</key><dict><key>CF$UID</key><integer>3</integer></dict><key>NSColorSpace</key><integer>1</integer><key>NSComponents</key><data>{}</data><key>NSCustomColorSpace</key><dict><key>CF$UID</key><integer>2</integer></dict><key>NSRGB</key><data>{}</data></dict>
<dict><key>$class</key><dict><key>CF$UID</key><integer>4</integer></dict><key>NSID</key><integer>7</integer></dict>
<dict><key>$classes</key><array><string>NSColor</string><string>NSObject</string></array><key>$classname</key><string>NSColor</string></dict>
<dict><key>$classes</key><array><string>NSColorSpace</string><string>NSObject</string></array><key>$classname</key><string>NSColorSpace</string></dict>
</array>
<key>$top</key><dict><key>root</key><dict><key>CF$UID</key><integer>1</integer></dict></dict>
<key>$version</key><integer>100000</integer>
</dict></plist>
"#,
        base64(components.as_bytes()),
        // NSRGB is NUL-terminated
        base64(format!("{components}\0").as_bytes()),
    );
    base64(archive.as_bytes())
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |n, (i, &b)| n | u32::from(b) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(TABLE[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn lua_palette(palette: &Palette) -> String {
    let mut out = String::from("-- Generated from palette.toml by `cargo run`: edit the palette, not this file\nreturn {\n");
    for (name, hex) in palette.iter().filter(|(name, _)| !name.starts_with("ansi.")) {
        out.push_str(&format!("\t{name} = \"{hex}\",\n"));
    }
    out.push_str("\t-- terminal colors 0 to 15\n\tansi = {\n");
    for name in ANSI {
        out.push_str(&format!("\t\t\"{}\",\n", palette[&format!("ansi.{name}")]));
    }
    out.push_str("\t},\n}\n");
    out
}

/// Every file under `dir`, sorted, so runs are reproducible.
fn files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.is_dir() {
            found.extend(files(&path)?);
        } else {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write(root: &Path, relative: &str, text: &str) -> Result<(), String> {
    let path = root.join(relative);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("wrote {relative}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette(extra: &str) -> Result<Palette, String> {
        let ansi: String = ANSI.iter().map(|name| format!("{name} = \"#000000\"\n")).collect();
        load(&format!("[colors]\nbg = \"#141415\"\nfg = \"#CDCDCD\"\n{extra}\n[ansi]\n{ansi}"))
    }

    #[test]
    fn resolves_references_and_lowercases() {
        let palette = palette("text = \"fg\"\nlabel = \"text\"").unwrap();
        assert_eq!(palette["label"], "#cdcdcd");
        assert_eq!(palette["ansi.red"], "#000000");
    }

    #[test]
    fn rejects_bad_palettes() {
        assert!(palette("x = \"#12345\"").unwrap_err().contains("not a #rrggbb"));
        assert!(palette("x = \"nope\"").unwrap_err().contains("names no color"));
        assert!(palette("a = \"b\"\nb = \"a\"").unwrap_err().contains("cycle"));
        assert!(load("[colors]\nbg = \"#000000\"").unwrap_err().contains("[ansi] has no black"));
    }

    #[test]
    fn renders_names_and_filters() {
        let palette = palette("").unwrap();
        assert_eq!(render("a {{ bg }} b {{ansi.red}}", &palette).unwrap(), "a #141415 b #000000");
        assert!(render("{{nope}}", &palette).unwrap_err().contains("unknown color {{nope}}"));
        assert!(render("{{bg|upper}}", &palette).unwrap_err().contains("unknown filter"));
        assert!(render("{{bg", &palette).is_err());
        assert_eq!(render("{{bg|nscolor:0.8}}", &palette).unwrap(), nscolor("#141415", "0.8"));
    }

    #[test]
    fn encodes_base64() {
        let cases = [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")];
        for (input, expected) in cases {
            assert_eq!(base64(input.as_bytes()), expected);
        }
    }
}
