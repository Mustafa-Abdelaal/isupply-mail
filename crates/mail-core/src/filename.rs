//! Attachment names are chosen by the sender, so they are made safe before anyone sees or saves
//! them (threat T4, `docs/domain/mime.md`).

/// Characters that reorder the text around them, so that `fdp.exe` can read as `exe.pdf`.
const BIDI_CONTROLS: [char; 12] = [
    '\u{061c}', '\u{200e}', '\u{200f}', '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}',
    '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}',
];

/// Characters Windows does not allow in a file name, path separators aside.
const WINDOWS_FORBIDDEN: [char; 7] = ['<', '>', ':', '"', '|', '?', '*'];

const EXECUTABLE_EXTENSIONS: [&str; 30] = [
    "exe", "bat", "cmd", "com", "scr", "pif", "msi", "msp", "js", "jse", "vbs", "vbe", "wsf",
    "wsh", "ps1", "hta", "cpl", "jar", "lnk", "reg", "iso", "img", "dmg", "app", "apk", "sh",
    "docm", "xlsm", "pptm", "appimage",
];

/// The safe form of `raw` (`None` when nothing safe is left of it) and the risks found in it,
/// named as in `fixtures/email/manifest.json`.
pub(crate) fn neutralise(raw: &str) -> (Option<String>, Vec<&'static str>) {
    let mut risks = Vec::new();
    if raw.contains(BIDI_CONTROLS) {
        risks.push("bidi_control_chars");
    }
    if raw.contains(['/', '\\']) || raw.starts_with("..") {
        risks.push("path_traversal");
    }
    if raw.chars().any(char::is_control) {
        risks.push("control_chars");
    }

    let visible: String = raw
        .chars()
        .filter(|c| !c.is_control() && !BIDI_CONTROLS.contains(c))
        .collect();
    let base = visible
        .rsplit(['/', '\\'])
        .find(|segment| !segment.is_empty())
        .unwrap_or("");
    let mut name = String::with_capacity(base.len());
    for c in base.chars() {
        let c = if WINDOWS_FORBIDDEN.contains(&c) {
            '_'
        } else {
            c
        };
        if !(c == '.' && name.ends_with('.')) {
            name.push(c);
        }
    }
    let name = name.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if name.is_empty() {
        return (None, risks);
    }

    if name
        .rsplit_once('.')
        .is_some_and(|(_, ext)| EXECUTABLE_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
    {
        risks.push("executable_extension");
    }
    if is_reserved_on_windows(name) {
        risks.push("windows_reserved_name");
        return (Some(format!("_{name}")), risks);
    }
    (Some(name.to_string()), risks)
}

/// Whether Windows takes `name` for a device, whatever its extension.
fn is_reserved_on_windows(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").trim().to_lowercase();
    let numbered = stem
        .strip_prefix("com")
        .or_else(|| stem.strip_prefix("lpt"));
    matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
        || numbered.is_some_and(|n| {
            matches!(
                n,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
}
