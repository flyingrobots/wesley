//! Interpret only the exact scalar constraints emitted by WT02. A field name,
//! description or example value cannot designate a scalar.

use serde_json::{Value, json};

pub(super) fn refusal(rule: &Value, text: &str) -> Option<&'static str> {
    if let Some(choices) = rule.get("enum").and_then(Value::as_array) {
        return (!choices.iter().any(|choice| choice == text)).then_some("enum");
    }
    if rule == &json!({"type":"string"}) {
        return None;
    }
    if rule
        == &json!({"type":"string", "minLength":10,"maxLength":10,
        "pattern":"^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$"})
    {
        return (!date(text)).then_some("date");
    }
    if rule == &json!({"type":"string","minLength":64,"maxLength":64,"pattern":"^[0-9a-f]{64}$"}) {
        let valid = text.len() == 64 && text.bytes().all(|b| matches!(b,b'0'..=b'9' | b'a'..=b'f'));
        return (!valid).then_some("digest");
    }
    if rule
        == &json!({"type":"string","minLength":1,"pattern":r"^[^/]+(/[^/]+)*$",
        "not":{"pattern":r"[:\\\u0000-\u001f\u007f-\u009f]|(^|/)\.{1,2}(/|$)"}})
    {
        let invalid = text.split('/').any(|part| matches!(part, "" | "." | ".."))
            || text
                .chars()
                .any(|ch| ch.is_control() || matches!(ch, '\\' | ':'));
        return invalid.then_some("path");
    }
    Some("schema")
}

fn date(text: &str) -> bool {
    let mut parts = text.split('-');
    let (Some(y), Some(m), Some(d), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    if (y.len(), m.len(), d.len()) != (4, 2, 2)
        || !y
            .bytes()
            .chain(m.bytes())
            .chain(d.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (y.parse::<u16>(), m.parse::<u8>(), d.parse::<u8>())
    else {
        return false;
    };
    let leap = year.is_multiple_of(400) || year.is_multiple_of(4) && !year.is_multiple_of(100);
    let last = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return false,
    };
    year != 0 && (1..=last).contains(&day)
}
