// The theme model behind Settings > General > Appearance's themes
// (docs/specs/themes.md): the shareable JSON, the saved form, names and ids,
// the editor's readability checks and the move from the old accent settings.
// Plain data, so it tests without a window.

use crate::accent::{contrast_ratio, format_hex, parse_hex};
use serde_json::{json, Map, Value};
use std::fmt;

/// The "threadbearTheme" number in shared JSON.
pub const FORMAT: u64 = 1;
pub const DEFAULT_ID: &str = "default";
pub const DEFAULT_NAME: &str = "Default";
/// Text on a background needs this much contrast to be called readable.
pub const TEXT_CONTRAST: f64 = 4.5;
/// What the update calls the theme it builds from the old accent settings.
pub const MIGRATED_NAME: &str = "My theme";

/// The bear colours, in the editor's swatch order.
pub const BEAR_COLOURS: [(&str, u32); 8] = [
    ("Fur", 0xd69454),
    ("Honey", 0xe0a33a),
    ("Berry", 0xc2414b),
    ("Rose", 0xd9668c),
    ("Plum", 0x8a5cc2),
    ("Sky", 0x3e8ed0),
    ("Moss", 0x5e9b4f),
    ("Slate", 0x6b7280),
];

/// One look's colours as 0xrrggbb. None keeps the system's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Half {
    pub background: Option<u32>,
    pub accent: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub light: Half,
    pub dark: Half,
}

pub fn default_theme() -> Theme {
    Theme {
        id: DEFAULT_ID.to_string(),
        name: DEFAULT_NAME.to_string(),
        light: Half::default(),
        dark: Half::default(),
    }
}

impl Theme {
    pub fn is_builtin(&self) -> bool {
        self.id == DEFAULT_ID
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportError {
    NotJson,
    NotATheme,
    NewerFormat(u64),
    NoName,
    /// The field path, like "dark.accent".
    BadColour(String),
    /// "light" or "dark": the half whose text would be hard to read.
    HardToRead(&'static str),
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImportError::NotJson => write!(f, "This isn't a theme: it isn't JSON."),
            ImportError::NotATheme => write!(f, "This isn't a Threadbear theme."),
            ImportError::NewerFormat(_) => write!(f, "This theme is from a newer Threadbear."),
            ImportError::NoName => write!(f, "The theme has no name."),
            ImportError::BadColour(path) => {
                write!(f, "{path} is not a hex colour like #e8006a.")
            }
            ImportError::HardToRead(half) => {
                write!(f, "Text would be hard to read in the {half} look.")
            }
        }
    }
}

fn half_value(half: &Half) -> Value {
    let colour = |c: Option<u32>| c.map_or(Value::Null, |c| Value::String(format_hex(c)));
    json!({ "background": colour(half.background), "accent": colour(half.accent) })
}

fn share_object(theme: &Theme) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert("threadbearTheme".into(), json!(FORMAT));
    map.insert("name".into(), json!(theme.name));
    map.insert("light".into(), half_value(&theme.light));
    map.insert("dark".into(), half_value(&theme.dark));
    map
}

/// The text Copy theme puts on the clipboard: no id, since the importer picks one.
pub fn to_share_json(theme: &Theme) -> String {
    serde_json::to_string_pretty(&Value::Object(share_object(theme))).unwrap_or_default()
}

fn parse_colour(
    half: &Map<String, Value>,
    half_name: &str,
    field: &str,
) -> Result<Option<u32>, ImportError> {
    match half.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => parse_hex(s)
            .map(Some)
            .ok_or_else(|| ImportError::BadColour(format!("{half_name}.{field}"))),
        Some(_) => Err(ImportError::BadColour(format!("{half_name}.{field}"))),
    }
}

fn parse_half(value: Option<&Value>, half_name: &str) -> Result<Half, ImportError> {
    match value {
        None | Some(Value::Null) => Ok(Half::default()),
        Some(Value::Object(map)) => Ok(Half {
            background: parse_colour(map, half_name, "background")?,
            accent: parse_colour(map, half_name, "accent")?,
        }),
        Some(_) => Err(ImportError::BadColour(half_name.to_string())),
    }
}

fn parse_object(value: &Value) -> Result<Theme, ImportError> {
    let Some(map) = value.as_object() else {
        return Err(ImportError::NotATheme);
    };
    let Some(format) = map.get("threadbearTheme").and_then(Value::as_u64) else {
        return Err(ImportError::NotATheme);
    };
    if format > FORMAT {
        return Err(ImportError::NewerFormat(format));
    }
    let name = map
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .ok_or(ImportError::NoName)?;
    Ok(Theme {
        id: String::new(),
        name: name.to_string(),
        light: parse_half(map.get("light"), "light")?,
        dark: parse_half(map.get("dark"), "dark")?,
    })
}

/// Reads shared JSON. The theme comes back with an empty id for the caller to fill.
pub fn parse_share_json(text: &str) -> Result<Theme, ImportError> {
    let value: Value = serde_json::from_str(text).map_err(|_| ImportError::NotJson)?;
    parse_object(&value)
}

/// The shared object plus its id, as `desktop-settings.json` keeps it.
pub fn to_saved(theme: &Theme) -> Value {
    let mut map = share_object(theme);
    map.insert("id".into(), json!(theme.id));
    Value::Object(map)
}

/// Reads the saved list. The second list is the raw entries skipped, as a
/// hand edit or a newer build left them: the caller writes them back so they
/// are never lost.
pub fn split_saved(values: &[Value]) -> (Vec<Theme>, Vec<Value>) {
    let mut themes: Vec<Theme> = Vec::new();
    let mut skipped: Vec<Value> = Vec::new();
    for value in values {
        let id = value.get("id").and_then(Value::as_str).unwrap_or("").trim();
        let theme = match parse_object(value) {
            Ok(theme)
                if !id.is_empty() && id != DEFAULT_ID && !themes.iter().any(|t| t.id == id) =>
            {
                theme
            }
            _ => {
                skipped.push(value.clone());
                continue;
            }
        };
        themes.push(Theme {
            id: id.to_string(),
            ..theme
        });
    }
    (themes, skipped)
}

/// Reads the saved list, skipping what a hand edit or a newer build left unreadable.
pub fn from_saved(values: &[Value]) -> Vec<Theme> {
    split_saved(values).0
}

/// Refuses a theme whose text would be hard to read in a half that sets a
/// background (None is the system's own and is fine). For a new theme coming
/// in, never for one already saved.
pub fn check_readable(theme: &Theme) -> Result<(), ImportError> {
    for (name, half, dark) in [("light", &theme.light, false), ("dark", &theme.dark, true)] {
        if half
            .background
            .is_some_and(|bg| text_hard_to_read(bg, dark))
        {
            return Err(ImportError::HardToRead(name));
        }
    }
    Ok(())
}

/// `wanted` trimmed, with " 2", " 3"... added until no theme (or Default) has it.
pub fn unique_name(wanted: &str, taken: &[&str]) -> String {
    let base = wanted.trim();
    let is_taken = |name: &str| {
        name.eq_ignore_ascii_case(DEFAULT_NAME)
            || taken.iter().any(|t| t.trim().eq_ignore_ascii_case(name))
    };
    if !is_taken(base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base} {n}"))
        .find(|candidate| !is_taken(candidate))
        .unwrap_or_default()
}

/// A stable id from the name, so a renamed theme keeps the id it was saved under.
pub fn new_id(name: &str, taken_ids: &[&str]) -> String {
    let mut slug = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-');
    let base = if slug.is_empty() { "theme" } else { slug };
    let is_taken = |id: &str| id == DEFAULT_ID || taken_ids.contains(&id);
    if !is_taken(base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base}-{n}"))
        .find(|candidate| !is_taken(candidate))
        .unwrap_or_default()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameProblem {
    Empty,
    Taken,
}

impl fmt::Display for NameProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NameProblem::Empty => write!(f, "Give the theme a name."),
            NameProblem::Taken => write!(f, "Another theme already has this name."),
        }
    }
}

/// The editor's name rule. `others` are the user's other themes, not the one being edited.
pub fn check_name(name: &str, others: &[&str]) -> Result<String, NameProblem> {
    let name = name.trim();
    if name.is_empty() {
        return Err(NameProblem::Empty);
    }
    let same = |other: &str| other.trim().eq_ignore_ascii_case(name);
    if same(DEFAULT_NAME) || others.iter().any(|o| same(o)) {
        return Err(NameProblem::Taken);
    }
    Ok(name.to_string())
}

/// A light half that leaves black text under 4.5:1, or a dark half that
/// leaves white text under it. `background` is the colour actually drawn.
pub fn text_hard_to_read(background: u32, dark: bool) -> bool {
    let text = if dark { 0xffffff } else { 0x000000 };
    contrast_ratio(text, background) < TEXT_CONTRAST
}

/// A rough colour name for the contrast line, from hue, saturation and lightness.
pub fn colour_word(rgb: u32) -> &'static str {
    let channel = |shift: u32| f64::from((rgb >> shift) & 0xff) / 255.;
    let (r, g, b) = (channel(16), channel(8), channel(0));
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let lightness = (max + min) / 2.;
    let delta = max - min;
    if lightness < 0.12 {
        return "black";
    }
    if lightness > 0.94 {
        return "white";
    }
    let saturation = if delta == 0. {
        0.
    } else {
        delta / (1. - (2. * lightness - 1.).abs())
    };
    if saturation < 0.15 {
        return "grey";
    }
    let hue = if max == r {
        60. * ((g - b) / delta).rem_euclid(6.)
    } else if max == g {
        60. * ((b - r) / delta + 2.)
    } else {
        60. * ((r - g) / delta + 4.)
    };
    match hue {
        h if !(15. ..345.).contains(&h) => "red",
        h if h < 40. => "orange",
        h if h < 70. => "yellow",
        h if h < 160. => "green",
        h if h < 195. => "teal",
        h if h < 255. => "blue",
        h if h < 290. => "purple",
        _ => "pink",
    }
}

/// The line under an editor column: the accent against the background, both as drawn.
pub fn contrast_line(accent: u32, background: u32) -> String {
    let ratio = contrast_ratio(accent, background);
    let mut word = colour_word(accent).to_string();
    if let Some(first) = word.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    let verdict = if ratio >= 3. {
        "easy to see"
    } else {
        "hard to see on this background"
    };
    format!(
        "{word} on {}: {ratio:.2}:1, {verdict}",
        colour_word(background)
    )
}

/// The theme for a launch whose settings still have the old accent keys and no
/// `theme` key. None when the old settings changed nothing.
pub fn migrate(
    accent: Option<&str>,
    accent_custom: Option<&str>,
    pure_black: Option<bool>,
) -> Option<Theme> {
    let colour = match accent.map(|a| a.trim().to_ascii_lowercase()) {
        Some(a) if a == "custom" => accent_custom.and_then(parse_hex),
        Some(a) => BEAR_COLOURS
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(&a))
            .map(|(_, rgb)| *rgb),
        None => None,
    };
    let black = pure_black == Some(true);
    if colour.is_none() && !black {
        return None;
    }
    Some(Theme {
        id: new_id(MIGRATED_NAME, &[]),
        name: MIGRATED_NAME.to_string(),
        light: Half {
            background: None,
            accent: colour,
        },
        dark: Half {
            background: black.then_some(0x000000),
            accent: colour,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cs_dev() -> Theme {
        Theme {
            id: "cs-dev".into(),
            name: "cs-dev".into(),
            light: Half {
                background: Some(0xfff4f8),
                accent: Some(0xe8006a),
            },
            dark: Half {
                background: Some(0x000000),
                accent: Some(0xe8006a),
            },
        }
    }

    #[test]
    fn share_json_has_the_spec_keys() {
        let value: Value = serde_json::from_str(&to_share_json(&cs_dev())).unwrap();
        assert_eq!(
            value,
            json!({"threadbearTheme":1,"name":"cs-dev",
                "light":{"background":"#fff4f8","accent":"#e8006a"},
                "dark":{"background":"#000000","accent":"#e8006a"}})
        );
    }

    #[test]
    fn share_json_round_trips() {
        let back = parse_share_json(&to_share_json(&cs_dev())).unwrap();
        assert_eq!((back.id.as_str(), back.name.as_str()), ("", "cs-dev"));
        assert_eq!((back.light, back.dark), (cs_dev().light, cs_dev().dark));
        let text = to_share_json(&default_theme());
        assert!(text.contains("null"));
        let back = parse_share_json(&text).unwrap();
        assert_eq!(back.name, "Default");
        assert_eq!((back.light, back.dark), (Half::default(), Half::default()));
    }

    #[test]
    fn parse_is_tolerant() {
        let t = parse_share_json(
            r#"{"threadbearTheme":1,"name":" x ","extra":1,"dark":{"accent":"E8006A","more":2}}"#,
        )
        .unwrap();
        assert_eq!(t.name, "x");
        assert_eq!(t.light, Half::default());
        assert_eq!(
            t.dark,
            Half {
                background: None,
                accent: Some(0xe8006a)
            }
        );
        assert!(parse_share_json(r#"{"threadbearTheme":1,"name":"x","light":null}"#).is_ok());
    }

    #[test]
    fn parse_refuses_what_is_not_a_theme() {
        let err = |s: &str| parse_share_json(s).unwrap_err();
        assert_eq!(err("nope"), ImportError::NotJson);
        assert_eq!(err(r#"{"name":"x"}"#), ImportError::NotATheme);
        assert_eq!(
            err(r#"{"threadbearTheme":2,"name":"x"}"#),
            ImportError::NewerFormat(2)
        );
        assert_eq!(
            err(r#"{"threadbearTheme":1,"name":"  "}"#),
            ImportError::NoName
        );
        assert_eq!(err(r#"{"threadbearTheme":1}"#), ImportError::NoName);
        let bad = err(r##"{"threadbearTheme":1,"name":"x","light":{"accent":"#zzz"}}"##);
        assert_eq!(bad, ImportError::BadColour("light.accent".into()));
        assert!(bad.to_string().contains("light.accent"));
        assert_eq!(
            err(r#"{"threadbearTheme":1,"name":"x","dark":{"background":5}}"#),
            ImportError::BadColour("dark.background".into())
        );
        let half = err(r#"{"threadbearTheme":1,"name":"x","dark":"x"}"#);
        assert_eq!(half, ImportError::BadColour("dark".into()));
        assert!(half.to_string().contains("dark"));
    }

    #[test]
    fn from_saved_skips_bad_entries() {
        let good = to_saved(&cs_dev());
        let mut default_id = to_saved(&cs_dev());
        default_id["id"] = json!("default");
        let mut no_id = to_saved(&cs_dev());
        no_id.as_object_mut().unwrap().remove("id");
        let mut empty_id = to_saved(&cs_dev());
        empty_id["id"] = json!("");
        let mut other = to_saved(&cs_dev());
        other["id"] = json!("other");
        let list = [
            json!(5),
            good.clone(),
            default_id,
            no_id,
            empty_id,
            good,
            other,
        ];
        let ids: Vec<String> = from_saved(&list).into_iter().map(|t| t.id).collect();
        assert_eq!(ids, ["cs-dev", "other"]);
        assert_eq!(from_saved(&[to_saved(&cs_dev())])[0], cs_dev());
    }

    #[test]
    fn split_saved_keeps_what_it_skipped() {
        let mut newer = to_saved(&cs_dev());
        newer["threadbearTheme"] = json!(2);
        newer["id"] = json!("later");
        let good = to_saved(&cs_dev());
        let (themes, skipped) = split_saved(&[newer.clone(), good, json!(5)]);
        assert_eq!(themes.len(), 1);
        assert_eq!(skipped, [newer, json!(5)]);
    }

    #[test]
    fn check_readable_names_the_half() {
        let mut theme = cs_dev();
        theme.light.background = Some(0x202020);
        assert_eq!(
            check_readable(&theme),
            Err(ImportError::HardToRead("light"))
        );
        assert_eq!(
            ImportError::HardToRead("light").to_string(),
            "Text would be hard to read in the light look."
        );
        theme.light.background = None;
        theme.dark.background = Some(0xe0e0e0);
        assert_eq!(check_readable(&theme), Err(ImportError::HardToRead("dark")));
        theme.dark.background = Some(0x000000);
        assert_eq!(check_readable(&theme), Ok(()));
    }

    #[test]
    fn unique_name_counts_up() {
        assert_eq!(unique_name("cs-dev", &[]), "cs-dev");
        assert_eq!(unique_name(" cs-dev ", &["cs-dev"]), "cs-dev 2");
        assert_eq!(unique_name("cs-dev", &["cs-dev", "cs-dev 2"]), "cs-dev 3");
        assert_eq!(unique_name("default", &[]), "default 2");
    }

    #[test]
    fn new_id_is_a_free_slug() {
        assert_eq!(new_id("My theme", &[]), "my-theme");
        assert_eq!(new_id("cs-dev", &[]), "cs-dev");
        assert_eq!(new_id("!!!", &[]), "theme");
        assert_eq!(new_id("Default", &[]), "default-2");
        assert_eq!(new_id("cs-dev", &["cs-dev"]), "cs-dev-2");
        assert_eq!(new_id("cs-dev", &["cs-dev", "cs-dev-2"]), "cs-dev-3");
    }

    #[test]
    fn check_name_rules() {
        assert_eq!(check_name("  ", &[]), Err(NameProblem::Empty));
        assert_eq!(check_name("default", &[]), Err(NameProblem::Taken));
        assert_eq!(check_name("Other", &["other"]), Err(NameProblem::Taken));
        assert_eq!(check_name(" Mine ", &["other"]), Ok("Mine".to_string()));
        assert!(NameProblem::Empty.to_string().contains("name"));
    }

    #[test]
    fn text_readability() {
        assert!(text_hard_to_read(0x202020, false));
        assert!(!text_hard_to_read(0xfff4f8, false));
        assert!(!text_hard_to_read(0x000000, true));
        assert!(text_hard_to_read(0xe0e0e0, true));
    }

    #[test]
    fn contrast_lines() {
        assert_eq!(
            contrast_line(0xe8006a, 0x000000),
            "Pink on black: 4.64:1, easy to see"
        );
        assert!(contrast_line(0x222222, 0x000000).ends_with("hard to see on this background"));
    }

    #[test]
    fn colour_words() {
        for (rgb, word) in [
            (0xe8006a, "pink"),
            (0x000000, "black"),
            (0xfff4f8, "white"),
            (0x3e8ed0, "blue"),
            (0x8a5cc2, "purple"),
            (0xd69454, "orange"),
            (0x5e9b4f, "green"),
            (0x6b7280, "grey"),
            (0xc2414b, "red"),
        ] {
            assert_eq!(colour_word(rgb), word, "{rgb:06x}");
        }
    }

    #[test]
    fn migrates_custom_accent_with_pure_black() {
        let t = migrate(Some("custom"), Some("#e8006a"), Some(true)).unwrap();
        assert_eq!((t.id.as_str(), t.name.as_str()), ("my-theme", "My theme"));
        assert_eq!(
            t.light,
            Half {
                background: None,
                accent: Some(0xe8006a)
            }
        );
        assert_eq!(
            t.dark,
            Half {
                background: Some(0),
                accent: Some(0xe8006a)
            }
        );
    }

    #[test]
    fn migrates_presets_and_pure_black_alone() {
        let t = migrate(Some("plum"), None, None).unwrap();
        let plum = Half {
            background: None,
            accent: Some(0x8a5cc2),
        };
        assert_eq!((t.light, t.dark), (plum, plum));
        let t = migrate(Some("system"), None, Some(true)).unwrap();
        assert_eq!(t.light, Half::default());
        assert_eq!(
            t.dark,
            Half {
                background: Some(0),
                accent: None
            }
        );
    }

    #[test]
    fn migrates_nothing_when_nothing_was_set() {
        assert!(migrate(Some("system"), None, None).is_none());
        assert!(migrate(None, None, Some(false)).is_none());
        assert!(migrate(Some("custom"), None, None).is_none());
        assert!(migrate(Some("custom"), Some("nope"), None).is_none());
    }
}
