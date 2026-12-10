//! Таблица последнего ответа. Поле `Result` раскладывается в строки:
//! объект — поля через пробел (`DeviceInfo Model`), массив — индекс (`Positions [0] Name`).
//! Известный числовой код пишется именем элемента, логическое — `True` или `False`.

use serde_json::Value;

use crate::descriptions::description_for;

use crate::{
    AgentType, CheckTimeZone, CheckType, DeviceClass, DeviceType, DocumentPrintState,
    ElectronicPaymentMethod, KmConfirmationType, LicenseStatus, LineStyle, MarkingPlannedStatus,
    MeasureOfQuantity, QueueState, QueueTaskStatus, ShiftState, SignCalculationObject,
    SignMethodCalculation, TaxSystem,
};

/// Строка таблицы «ключ — значение — описание».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportValue {
    pub key: String,
    pub value: String,
    pub description: String,
}

impl std::fmt::Display for ReportValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.value.as_str(), self.description.as_str()) {
            ("", "") => f.write_str(&self.key),
            (value, "") => write!(f, "{}: {value}", self.key),
            (value, description) => write!(f, "{}: {value} — {description}", self.key),
        }
    }
}

pub(crate) fn from_result(result: &Value) -> Vec<ReportValue> {
    let mut rows = Vec::new();
    add_rows(&mut rows, "", result);
    rows
}

fn add_rows(rows: &mut Vec<ReportValue>, key: &str, value: &Value) {
    match value {
        Value::Object(fields) => {
            for (name, child) in fields {
                let key = child_key(key, name);
                add_rows(rows, &key, child);
            }
        }
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                let key = child_key(key, &format!("[{index}]"));
                add_rows(rows, &key, item);
            }
        }
        Value::Null => {}
        // Скаляр на корне Result в C# пропускается (`key.Length > 0`).
        other if !key.is_empty() => {
            rows.push(ReportValue {
                description: description_for(key).to_string(),
                value: cell_text(key, other),
                key: key.to_string(),
            });
        }
        _ => {}
    }
}

fn child_key(key: &str, part: &str) -> String {
    if key.is_empty() {
        part.to_string()
    } else {
        format!("{key} {part}")
    }
}

fn last_part(key: &str) -> &str {
    key.rsplit(' ').next().unwrap_or(key)
}

pub(crate) fn cell_text(key: &str, value: &Value) -> String {
    match value {
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::String(text) => text.clone(),
        Value::Number(number) => number
            .as_i64()
            .and_then(|code| i32::try_from(code).ok())
            .and_then(|code| named_code(last_part(key), code))
            .map(str::to_string)
            .unwrap_or_else(|| {
                // Как GetRawText() в C#: сохраняем текст числа с сервера (`33.00`).
                number.as_str().to_string()
            }),
        _ => String::new(),
    }
}

fn named_code(leaf: &str, code: i32) -> Option<&'static str> {
    let leaf = leaf.to_ascii_lowercase();
    match leaf.as_str() {
        "shiftstate" => ShiftState::from_code(code).map(ShiftState::name),
        "tasktype" | "paymenttype" => CheckType::from_code(code).map(CheckType::name),
        "senttoprint" => QueueTaskStatus::from_code(code).map(QueueTaskStatus::name),
        "docstate" => DocumentPrintState::from_code(code).map(DocumentPrintState::name),
        "queuestate" => QueueState::from_code(code).map(QueueState::name),
        "deviceclass" => DeviceClass::from_code(code).map(DeviceClass::name),
        "timezone" => CheckTimeZone::from_code(code).map(CheckTimeZone::name),
        "driver" => DeviceType::from_code(code).map(DeviceType::name),
        "licensestatus" => LicenseStatus::from_code(code).map(LicenseStatus::name),
        "confirmationtype" => KmConfirmationType::from_code(code).map(KmConfirmationType::name),
        "plannedstatus" => MarkingPlannedStatus::from_code(code).map(MarkingPlannedStatus::name),
        "paymentmethod" => {
            ElectronicPaymentMethod::from_code(code).map(ElectronicPaymentMethod::name)
        }
        "signcalculationobject" => {
            SignCalculationObject::from_code(code).map(SignCalculationObject::name)
        }
        "signmethodcalculation" => {
            SignMethodCalculation::from_code(code).map(SignMethodCalculation::name)
        }
        "measureofquantity" => MeasureOfQuantity::from_code(code).map(MeasureOfQuantity::name),
        "agentsign" | "signsubjectcalculationagent" => {
            AgentType::from_code(code).map(AgentType::name)
        }
        "taxvariant" | "taxtype" => TaxSystem::from_code(code).map(TaxSystem::name),
        "linestyle" => LineStyle::from_code(code).map(LineStyle::name),
        _ => None,
    }
}
