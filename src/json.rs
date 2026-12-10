//! Текст JSON запроса: порядок свойств как собраны, отступ в два пробела,
//! перевод строки `\r\n`, шкала `decimal` сохраняется.

use chrono::{Datelike, NaiveDateTime, Timelike};
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Bool(bool),
    Int(i32),
    Decimal(Decimal),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    pub fn string(value: impl Into<String>) -> Self {
        Self::String(value.into())
    }

    pub(crate) fn amount(value: f64) -> Self {
        Self::Decimal(crate::amount::decimal_from_f64(value))
    }

    /// Текст тела запроса.
    pub fn to_request_body(&self) -> String {
        let mut out = String::new();
        write_node(&mut out, self, 0);
        out
    }
}

/// Дата коррекции: `2026-12-02T15:04:05`, миллисекунды без хвостовых нулей.
pub(crate) fn format_date(value: NaiveDateTime) -> String {
    let base = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        value.year(),
        value.month(),
        value.day(),
        value.hour(),
        value.minute(),
        value.second()
    );
    let millis = value.nanosecond() / 1_000_000;
    if millis == 0 {
        return base;
    }
    let mut fraction = format!("{millis:03}");
    while fraction.ends_with('0') {
        fraction.pop();
    }
    format!("{base}.{fraction}")
}

fn write_node(out: &mut String, node: &Json, indent: usize) {
    match node {
        Json::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
        Json::Int(value) => out.push_str(&value.to_string()),
        Json::Decimal(value) => out.push_str(&value.to_string()),
        Json::String(value) => write_string(out, value),
        Json::Array(items) => {
            write_collection(out, indent, '[', ']', items, |out, item, indent| {
                write_node(out, item, indent);
            });
        }
        Json::Object(fields) => {
            write_collection(
                out,
                indent,
                '{',
                '}',
                fields,
                |out, (name, value), indent| {
                    write_string(out, name);
                    out.push_str(": ");
                    write_node(out, value, indent);
                },
            );
        }
    }
}

fn write_collection<T>(
    out: &mut String,
    indent: usize,
    open: char,
    close: char,
    items: &[T],
    write_item: impl Fn(&mut String, &T, usize),
) {
    out.push(open);
    if items.is_empty() {
        out.push(close);
        return;
    }
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("\r\n");
        push_indent(out, indent + 1);
        write_item(out, item, indent + 1);
    }
    out.push_str("\r\n");
    push_indent(out, indent);
    out.push(close);
}

fn push_indent(out: &mut String, indent: usize) {
    for _ in 0..indent {
        out.push_str("  ");
    }
}

fn write_string(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        write_char(out, ch);
    }
    out.push('"');
}

fn write_char(out: &mut String, ch: char) {
    match ch {
        '\u{0008}' => out.push_str("\\b"),
        '\t' => out.push_str("\\t"),
        '\n' => out.push_str("\\n"),
        '\u{000c}' => out.push_str("\\f"),
        '\r' => out.push_str("\\r"),
        '"' => out.push_str("\\\""),
        '\\' => out.push_str("\\\\"),
        ch if (ch as u32) < 0x20 => write_hex(out, ch as u32),
        ch => out.push(ch),
    }
}

fn write_hex(out: &mut String, cp: u32) {
    out.push_str(&format!("\\u{cp:04X}"));
}

pub fn object(fields: impl IntoIterator<Item = (&'static str, Option<Json>)>) -> Json {
    Json::Object(
        fields
            .into_iter()
            .filter_map(|(name, value)| value.map(|value| (name.to_string(), value)))
            .collect(),
    )
}

/// Блок запроса. Все значения пустые — блок не уходит.
/// Пустая строка и сумма 0 внутри непустого блока остаются.
pub fn group(fields: impl IntoIterator<Item = (&'static str, Option<Json>)>) -> Option<Json> {
    let fields: Vec<_> = fields.into_iter().collect();
    let filled = fields
        .iter()
        .any(|(_, value)| value.as_ref().is_some_and(|item| !is_empty(item)));
    if filled { Some(object(fields)) } else { None }
}

fn is_empty(value: &Json) -> bool {
    match value {
        Json::String(text) => text.is_empty(),
        Json::Decimal(number) => number.is_zero(),
        Json::Array(items) => items.is_empty(),
        _ => false,
    }
}

pub fn null_if_blank(value: &str) -> Option<Json> {
    if value.trim().is_empty() {
        None
    } else {
        Some(Json::string(value))
    }
}

/// Пустой список не уходит. Непустой, даже из пустых строк, остаётся.
pub(crate) fn string_list(values: &[String]) -> Option<Json> {
    if values.is_empty() {
        None
    } else {
        Some(Json::Array(
            values.iter().cloned().map(Json::string).collect(),
        ))
    }
}

pub(crate) fn merge(
    mut base: Json,
    fields: impl IntoIterator<Item = (&'static str, Option<Json>)>,
) -> Json {
    let Json::Object(items) = &mut base else {
        return base;
    };
    items.extend(
        fields
            .into_iter()
            .filter_map(|(name, value)| value.map(|value| (name.to_string(), value))),
    );
    base
}
