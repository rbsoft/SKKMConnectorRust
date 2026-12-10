//! Строки списков ответа: счётчики смены, кассы и лицензии ККТ.

use chrono::NaiveDateTime;
use rust_decimal::Decimal;

use crate::{DeviceType, Show};

/// Итог по одному типу операции: приход, возврат прихода, расход, возврат расхода.
#[derive(Debug, Clone, PartialEq)]
#[allow(non_snake_case)]
pub struct Counter {
    pub Operation: String,
    pub Count: i32,
    pub Sum: Decimal,
    pub SalesCorrectionCount: i32,
    pub SalesCorrectionSum: Decimal,
    pub Cash: Decimal,
    pub Electronically: Decimal,
    pub Prepaid: Decimal,
    pub Credit: Decimal,
    pub Barter: Decimal,
    pub DiscountSum: Decimal,
    pub DiscountCount: i32,
    pub AddingSum: Decimal,
    pub AddingCount: i32,
}

/// Касса из списка устройств или из пула.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct DeviceListResponse {
    pub DeviceName: String,
    pub Driver: Show<DeviceType>,
    pub Pool: String,
    pub DeviceStatusDescription: String,
}

/// Лицензия ККТ.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct KktLicense {
    pub Number: i32,
    pub Name: String,
    pub ValidFrom: Show<NaiveDateTime>,
    pub ValidUntil: Show<NaiveDateTime>,
    pub UnitVersion: String,
    pub Description: String,
    pub IsActive: bool,
}
