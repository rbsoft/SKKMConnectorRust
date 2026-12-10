//! Перечисления ФФД и Сервера ККМ.
//!
//! На провод уходят числом (`code`), кроме [`TaxRate`]: сервер ждёт строку ставки.
//! Печать в `{}` — имя элемента: `Opened`, `Sale`.

macro_rules! wire_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $($(#[$vmeta:meta])* $variant:ident = $value:expr),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[repr(i32)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        $vis enum $name {
            $($(#[$vmeta])* $variant = $value),*
        }

        impl $name {
            /// Число, которым значение уходит на сервер и приходит в ответе.
            pub const fn code(self) -> i32 {
                self as i32
            }

            /// Разбор числа ответа. Кода нет среди элементов — `None`.
            pub const fn from_code(code: i32) -> Option<Self> {
                match code {
                    $($value => Some(Self::$variant),)*
                    _ => None,
                }
            }

            /// Имя элемента. Им печатается значение и подписывается код в таблице ответа.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => stringify!($variant),)*
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.name())
            }
        }
    };
}

/// Необязательное значение, которое печатается в `{}`.
/// Нет значения — пустая строка, есть — его обычный текст.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Show<T>(pub Option<T>);

impl<T> Show<T> {
    pub const fn get(self) -> Option<T>
    where
        T: Copy,
    {
        self.0
    }
}

impl<T> From<T> for Show<T> {
    fn from(value: T) -> Self {
        Self(Some(value))
    }
}

impl<T> From<Option<T>> for Show<T> {
    fn from(value: Option<T>) -> Self {
        Self(value)
    }
}

impl<T: std::fmt::Display> std::fmt::Display for Show<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(value) = &self.0 {
            write!(f, "{value}")
        } else {
            Ok(())
        }
    }
}

mod agent_type;
mod barcode_type;
mod check_time_zone;
mod check_type;
mod correction_types;
mod device_class;
mod device_type;
mod document_print_state;
mod electronic_payment_method;
mod km_confirmation_type;
mod license_status;
mod line_style;
mod local_module_status;
mod marking_planned_status;
mod measure_of_quantity;
mod picture_alignment;
mod print_alignment;
mod print_font;
mod queue_state;
mod queue_task_status;
mod shift_state;
mod sign_calculation_object;
mod sign_method_calculation;
mod tax_rate;
mod tax_system;

pub use agent_type::AgentType;
pub use barcode_type::BarcodeType;
pub use check_time_zone::CheckTimeZone;
pub use check_type::CheckType;
pub use correction_types::CorrectionTypes;
pub use device_class::DeviceClass;
pub use device_type::DeviceType;
pub use document_print_state::DocumentPrintState;
pub use electronic_payment_method::ElectronicPaymentMethod;
pub use km_confirmation_type::KmConfirmationType;
pub use license_status::LicenseStatus;
pub use line_style::LineStyle;
pub use local_module_status::LocalModuleStatus;
pub use marking_planned_status::MarkingPlannedStatus;
pub use measure_of_quantity::MeasureOfQuantity;
pub use picture_alignment::PictureAlignment;
pub use print_alignment::PrintAlignment;
pub use print_font::PrintFont;
pub use queue_state::QueueState;
pub use queue_task_status::QueueTaskStatus;
pub use shift_state::ShiftState;
pub use sign_calculation_object::SignCalculationObject;
pub use sign_method_calculation::SignMethodCalculation;
pub use tax_rate::TaxRate;
pub use tax_system::TaxSystem;
