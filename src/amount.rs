//! Суммы в полях — `f64` (можно писать `120.0` и `1`). В JSON уходит короткий `Decimal`.

use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

/// Аргумент суммы: `1`, `1.5` или `Decimal`.
pub trait IntoAmount {
    fn to_f64(self) -> f64;
}

macro_rules! amount_from {
    ($($ty:ty),*) => {
        $(impl IntoAmount for $ty {
            fn to_f64(self) -> f64 {
                self as f64
            }
        })*
    };
}

amount_from!(i32, i64, u32, u64, f32, f64);

impl IntoAmount for Decimal {
    fn to_f64(self) -> f64 {
        ToPrimitive::to_f64(&self).unwrap_or(0.0)
    }
}

/// `1.67` остаётся `1.67`, без хвоста двоичной дроби.
pub(crate) fn decimal_from_f64(value: f64) -> Decimal {
    if !value.is_finite() {
        return Decimal::ZERO;
    }
    value.to_string().parse().unwrap_or(Decimal::ZERO)
}

pub(crate) fn f64_from_decimal(value: Decimal) -> f64 {
    ToPrimitive::to_f64(&value).unwrap_or(0.0)
}
