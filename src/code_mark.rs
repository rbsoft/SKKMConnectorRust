//! Результат проверки одного кода маркировки: объект `CodeMarkInfo` и элемент `codes`.

use serde_json::Value;

/// Поля одного кода. Нет поля — пустая строка, `false` или `None`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[allow(non_snake_case)]
pub struct CodeMarkInfo {
    pub Cis: String,
    pub DataMatrix: String,
    pub Valid: bool,
    pub PrintView: String,
    pub GroupIds: Vec<i32>,
    pub Verified: bool,
    pub Realizable: bool,
    pub Utilised: bool,
    pub Found: bool,
    pub ExpireDate: String,
    pub VariableExpirations: String,
    pub ProductionDate: String,
    pub ProductWeight: Option<i32>,
    pub PrVetDocument: String,
    pub IsOwner: Option<bool>,
    pub ErrorCode: Option<i32>,
    pub ServiceCode: String,
    pub Message: String,
    pub IsTracking: bool,
    pub Sold: bool,
    pub Gtin: String,
    pub PackageType: String,
    pub Parent: String,
    pub ProducerInn: String,
    pub Mrp: Option<i32>,
    pub GrayZone: bool,
    pub Smp: Option<i32>,
    pub IsBlocked: bool,
    pub IsGreyGtin: bool,
    pub Ogvs: Vec<String>,
    pub InnerUnitCount: Option<i32>,
    pub SoldUnitCount: Option<i32>,
    pub ProductionSerialNumber: String,
    pub ProductionBatchNumber: String,
    pub FactorySerialNumber: String,
    pub PackageQuantity: Option<i32>,
    pub EliminationState: Option<i32>,
}

pub(crate) fn from_value(value: &Value) -> Option<CodeMarkInfo> {
    if !value.is_object() {
        return None;
    }
    Some(CodeMarkInfo {
        Cis: text(value, "cis"),
        DataMatrix: text(value, "dataMatrix"),
        Valid: flag(value, "valid"),
        PrintView: text(value, "printView"),
        GroupIds: ints(value, "groupIds"),
        Verified: flag(value, "verified"),
        Realizable: flag(value, "realizable"),
        Utilised: flag(value, "utilised"),
        Found: flag(value, "found"),
        ExpireDate: text(value, "expireDate"),
        VariableExpirations: raw(value, "variableExpirations"),
        ProductionDate: text(value, "productionDate"),
        ProductWeight: optional_int(value, "productWeight"),
        PrVetDocument: text(value, "prVetDocument"),
        IsOwner: field(value, "isOwner").and_then(Value::as_bool),
        ErrorCode: optional_int(value, "errorCode"),
        ServiceCode: text(value, "code"),
        Message: text(value, "message"),
        IsTracking: flag(value, "isTracking"),
        Sold: flag(value, "sold"),
        Gtin: text(value, "gtin"),
        PackageType: text(value, "packageType"),
        Parent: text(value, "parent"),
        ProducerInn: text(value, "producerInn"),
        Mrp: optional_int(value, "mrp"),
        GrayZone: flag(value, "grayZone"),
        Smp: optional_int(value, "smp"),
        IsBlocked: flag(value, "isBlocked"),
        IsGreyGtin: flag(value, "isGreyGtin"),
        Ogvs: strings(value, "ogvs"),
        InnerUnitCount: optional_int(value, "innerUnitCount"),
        SoldUnitCount: optional_int(value, "soldUnitCount"),
        ProductionSerialNumber: text(value, "productionSerialNumber"),
        ProductionBatchNumber: text(value, "productionBatchNumber"),
        FactorySerialNumber: text(value, "factorySerialNumber"),
        PackageQuantity: optional_int(value, "packageQuantity"),
        EliminationState: optional_int(value, "eliminationState"),
    })
}

fn text(value: &Value, name: &str) -> String {
    field(value, name).map(text_of).unwrap_or_default()
}

fn raw(value: &Value, name: &str) -> String {
    match field(value, name) {
        Some(item) if item.is_object() || item.is_array() => item.to_string(),
        Some(item) => text_of(item),
        None => String::new(),
    }
}

fn text_of(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        _ => String::new(),
    }
}

fn flag(value: &Value, name: &str) -> bool {
    field(value, name).and_then(Value::as_bool).unwrap_or(false)
}

fn optional_int(value: &Value, name: &str) -> Option<i32> {
    let item = field(value, name)?;
    if !item.is_number() {
        return None;
    }
    item.as_i64()
        .or_else(|| item.as_f64().map(|number| number.trunc() as i64))
        .and_then(|number| i32::try_from(number).ok())
}

fn ints(value: &Value, name: &str) -> Vec<i32> {
    field(value, name)
        .and_then(Value::as_array)
        .map(|items| items.iter().map(group_id).collect())
        .unwrap_or_default()
}

fn group_id(value: &Value) -> i32 {
    value
        .as_i64()
        .and_then(|number| i32::try_from(number).ok())
        .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
        .unwrap_or(0)
}

fn strings(value: &Value, name: &str) -> Vec<String> {
    field(value, name)
        .and_then(Value::as_array)
        .map(|items| items.iter().map(text_of).collect())
        .unwrap_or_default()
}

fn field<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
    let object = value.as_object()?;
    if let Some(item) = object.get(name) {
        return Some(item);
    }
    object
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, item)| item)
}
