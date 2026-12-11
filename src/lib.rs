//! Коннектор Сервера ККМ.
//!
//! Один экземпляр — одна сессия с HTTP API `/PrintService/api/v4/`.
//! Сессия держит документ, собирает из него тело запроса и таблицу последнего ответа.

mod amount;
mod answer;
mod blocks;
mod calls;
mod code_mark;
mod connector;
mod descriptions;
mod enums;
mod json;
mod line;
mod position;
mod report;
mod request;
mod results;
mod session;

pub use blocks::{
    AgentData, Cashier, Customer, ElectronicPayment, IndustryAttribute, Marking,
    OperationalAttribute, Payments, TaxSums, UserAttribute, Vendor,
};
pub use code_mark::CodeMarkInfo;
pub use connector::SkkmConnector;
pub use enums::{
    AgentType, BarcodeType, CheckTimeZone, CheckType, CorrectionTypes, DeviceClass, DeviceType,
    DocumentPrintState, ElectronicPaymentMethod, KmConfirmationType, LicenseStatus, LineStyle,
    LocalModuleStatus, MarkingPlannedStatus, MeasureOfQuantity, PictureAlignment, PrintAlignment,
    PrintFont, QueueState, QueueTaskStatus, ShiftState, Show, SignCalculationObject,
    SignMethodCalculation, TaxRate, TaxSystem,
};
pub use position::{
    Fiscal, GoodCode, Position, PositionAgent, PositionIndustry, PositionTable, PositionVendor,
    TextLine,
};
pub use report::ReportValue;
pub use results::{Counter, DeviceListResponse, KktLicense};
pub use amount::IntoAmount;
pub use chrono::{NaiveDate, NaiveDateTime};
pub use rust_decimal::Decimal;
pub use session::{Canceller, HttpMethod};

/// Дата без времени: полночь указанного дня.
pub fn date(year: i32, month: u32, day: u32) -> NaiveDateTime {
    datetime(year, month, day, 0, 0, 0)
}

/// Дата и время.
pub fn datetime(
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
) -> NaiveDateTime {
    NaiveDate::from_ymd_opt(year, month, day)
        .expect("некорректная дата")
        .and_hms_opt(hour, minute, second)
        .expect("некорректное время")
}
