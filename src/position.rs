//! Строка документа. В чеке это один из видов: товар, текст, картинка, штрихкод или линия.

use crate::{
    AgentType, BarcodeType, LineStyle, MeasureOfQuantity, PictureAlignment, PrintAlignment,
    PrintFont, SignCalculationObject, SignMethodCalculation, TaxRate,
};

/// Таблица строк документа.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PositionTable {
    rows: Vec<Position>,
}

impl PositionTable {
    pub fn add_fiscal(&mut self, item: Fiscal) -> &mut Fiscal {
        self.rows.push(Position::Fiscal(Box::new(item)));
        let Some(Position::Fiscal(item)) = self.rows.last_mut() else {
            unreachable!("только что добавлена товарная строка");
        };
        item
    }

    pub fn add_text(&mut self, line: TextLine) -> &mut TextLine {
        self.rows.push(Position::Text(line));
        let Some(Position::Text(line)) = self.rows.last_mut() else {
            unreachable!("только что добавлена текстовая строка");
        };
        line
    }

    pub fn add_picture(&mut self, value: String, alignment: PictureAlignment) -> &mut Position {
        self.rows.push(Position::Picture { value, alignment });
        self.rows.last_mut().expect("строка только что добавлена")
    }

    pub fn add_barcode(
        &mut self,
        kind: BarcodeType,
        value: String,
        alignment: PrintAlignment,
    ) -> &mut Position {
        self.rows.push(Position::Barcode {
            kind,
            value,
            alignment,
        });
        self.rows.last_mut().expect("строка только что добавлена")
    }

    pub fn add_separator(&mut self, style: LineStyle) -> &mut Position {
        self.rows.push(Position::Separator(style));
        self.rows.last_mut().expect("строка только что добавлена")
    }

    pub fn clear(&mut self) {
        self.rows.clear();
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn as_slice(&self) -> &[Position] {
        &self.rows
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut Position> {
        self.rows.get_mut(index)
    }
}

impl std::ops::Index<usize> for PositionTable {
    type Output = Position;

    fn index(&self, index: usize) -> &Self::Output {
        &self.rows[index]
    }
}

/// Одна строка документа.
#[derive(Debug, Clone, PartialEq)]
pub enum Position {
    Fiscal(Box<Fiscal>),
    Text(TextLine),
    Picture {
        value: String,
        alignment: PictureAlignment,
    },
    Barcode {
        kind: BarcodeType,
        value: String,
        alignment: PrintAlignment,
    },
    Separator(LineStyle),
}

/// Товарная позиция. Пустые необязательные строки в JSON не пишутся.
///
/// Код маркировки: `Cis` — как есть (в JSON `GoodCodeData.Barcode`),
/// `Cis_Base64` — в Base64 (в JSON `GoodCodeData.MarkingCode`).
#[derive(Debug, Clone, PartialEq)]
#[allow(non_snake_case)]
pub struct Fiscal {
    pub name: String,
    /// По умолчанию 1.
    pub quantity: f64,
    pub price_with_discount: f64,
    pub sum_with_discount: f64,
    pub discount_sum: f64,
    pub tax: TaxRate,
    pub tax_sum: f64,
    pub department: i32,
    pub sign_calculation_object: Option<SignCalculationObject>,
    pub sign_method_calculation: Option<SignMethodCalculation>,
    pub measure_of_quantity: Option<MeasureOfQuantity>,
    /// Пустое значение на провод уходит как «шт».
    pub measurement_unit: String,
    pub excise_amount: Option<f64>,
    pub country_of_origin: String,
    pub customs_declaration: String,
    pub additional_attribute: String,
    /// Числитель дробного количества (тег 1293).
    pub FractionalQuantityNumerator: i32,
    /// Знаменатель дробного количества (тег 1294).
    pub FractionalQuantityDenominator: i32,
    /// Код маркировки (КИЗ) как есть.
    pub Cis: String,
    /// Считанный штрихкод маркировки в Base64.
    pub Cis_Base64: String,
    /// GTIN (код товара).
    pub GTIN: String,
    pub SerialNumber: String,
    pub CommodityGroup: String,
    /// «02» — мех, «05» — табак, «1520» — обувь.
    pub StampType: String,
    pub agent: PositionAgent,
    pub vendor: PositionVendor,
    pub industry: PositionIndustry,
    /// Печатается отдельной строкой сразу после товара.
    pub text: String,
    pub text_font: Option<PrintFont>,
    pub text_alignment: Option<PrintAlignment>,
}

impl Default for Fiscal {
    fn default() -> Self {
        Self {
            name: String::new(),
            quantity: 1.0,
            price_with_discount: 0.0,
            sum_with_discount: 0.0,
            discount_sum: 0.0,
            tax: TaxRate::None,
            tax_sum: 0.0,
            department: 0,
            sign_calculation_object: None,
            sign_method_calculation: None,
            measure_of_quantity: None,
            measurement_unit: String::new(),
            excise_amount: None,
            country_of_origin: String::new(),
            customs_declaration: String::new(),
            additional_attribute: String::new(),
            FractionalQuantityNumerator: 0,
            FractionalQuantityDenominator: 0,
            Cis: String::new(),
            Cis_Base64: String::new(),
            GTIN: String::new(),
            SerialNumber: String::new(),
            CommodityGroup: String::new(),
            StampType: String::new(),
            agent: PositionAgent::default(),
            vendor: PositionVendor::default(),
            industry: PositionIndustry::default(),
            text: String::new(),
            text_font: None,
            text_alignment: None,
        }
    }
}

/// Текст. Теги в начале строки (`[QR]`, `[center]`, `[line,dotted]`) разбираются при сборке JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextLine {
    pub text: String,
    pub font: Option<PrintFont>,
    pub alignment: Option<PrintAlignment>,
}

/// Агент по предмету расчёта. Блок уходит, когда заполнена операция.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PositionAgent {
    pub operation: String,
    pub sign: Option<AgentType>,
    pub paying_agent_phone: Vec<String>,
    pub receive_payments_operator_phone: Vec<String>,
    pub money_transfer_operator_phone: Vec<String>,
    pub money_transfer_operator_name: String,
    pub money_transfer_operator_address: String,
    pub money_transfer_operator_vatin: String,
}

/// Поставщик строки. Блок уходит, когда заполнено имя.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PositionVendor {
    pub name: String,
    pub phones: Vec<String>,
    pub vatin: String,
}

/// Отраслевой реквизит строки. Блок уходит, когда заполнен идентификатор ФОИВ.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PositionIndustry {
    pub identifier_foiv: String,
    pub document_date: String,
    pub document_number: String,
    pub attribute_value: String,
}
