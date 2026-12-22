use serde_json::Value;
use std::sync::OnceLock;

static TRANSLATIONS: OnceLock<Value> = OnceLock::new();

fn translations() -> &'static Value {
    TRANSLATIONS.get_or_init(|| {
        serde_json::from_str(include_str!("../assets/translations.json"))
            .expect("bundled locale catalog is valid JSON")
    })
}

pub fn text(language: &str, key: &str) -> String {
    translations()
        .get(language)
        .and_then(|locale| locale.get(key))
        .and_then(Value::as_str)
        .or_else(|| translations().get("en")?.get(key)?.as_str())
        .unwrap_or(key)
        .to_owned()
}

pub fn format(language: &str, key: &str, values: &[(&str, &str)]) -> String {
    let mut output = text(language, key);
    for (name, value) in values {
        output = output.replace(&format!("{{{name}}}"), value);
    }
    output
}
