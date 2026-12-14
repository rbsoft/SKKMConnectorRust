//! Строка документа в JSON: товар, текст, штрихкод, картинка или линия.

use base64::Engine;

use crate::json::{Json, group, null_if_blank, object, string_list};
use crate::{
    BarcodeType, Fiscal, LineStyle, MeasureOfQuantity, PictureAlignment, Position,
    PositionAgent, PositionIndustry, PositionVendor, PrintAlignment, PrintFont,
};

pub(crate) fn position_nodes(row: &Position) -> Vec<Json> {
    match row {
        Position::Fiscal(item) => {
            let mut nodes = vec![object([("FiscalString", Some(fiscal_string(item)))])];
            if !item.text.is_empty() {
                nodes.push(text_line(&item.text, item.text_font, item.text_alignment));
            }
            nodes
        }
        Position::Text(line) => vec![text_line(&line.text, line.font, line.alignment)],
        Position::Picture { value, alignment } => vec![picture(value, *alignment)],
        Position::Barcode {
            kind,
            value,
            alignment,
        } => {
            // Пустое значение — не Barcode, а пустой TextString.
            if value.is_empty() {
                vec![text_line("", None, None)]
            } else {
                vec![barcode(*kind, value, Some(*alignment))]
            }
        }
        Position::Separator(style) => vec![separator(*style)],
    }
}

fn fiscal_string(row: &Fiscal) -> Json {
    let measure = row.measure_of_quantity.unwrap_or(MeasureOfQuantity::Piece);
    let unit = if row.measurement_unit.is_empty() {
        "шт"
    } else {
        row.measurement_unit.as_str()
    };
    object([
        ("Name", Some(Json::string(&row.name))),
        (
            "Quantity",
            Some(Json::amount(row.quantity)),
        ),
        (
            "PriceWithDiscount",
            Some(Json::amount(row.price_with_discount)),
        ),
        (
            "SumWithDiscount",
            Some(Json::amount(row.sum_with_discount)),
        ),
        (
            "DiscountSum",
            Some(Json::amount(row.discount_sum)),
        ),
        ("Tax", Some(Json::string(row.tax.as_wire()))),
        (
            "TaxSum",
            Some(Json::amount(row.tax_sum)),
        ),
        ("Department", Some(Json::Int(row.department))),
        (
            "SignMethodCalculation",
            row.sign_method_calculation
                .map(|value| Json::Int(value.code())),
        ),
        (
            "SignCalculationObject",
            row.sign_calculation_object
                .map(|value| Json::Int(value.code())),
        ),
        ("MeasureOfQuantity", Some(Json::Int(measure.code()))),
        ("MeasurementUnit", Some(Json::string(unit))),
        (
            "ExciseAmount",
            row.excise_amount.map(Json::amount),
        ),
        ("CountryOfOrigin", null_if_blank(&row.country_of_origin)),
        (
            "CustomsDeclaration",
            null_if_blank(&row.customs_declaration),
        ),
        (
            "SignSubjectCalculationAgent",
            row.agent.sign.map(|value| Json::Int(value.code())),
        ),
        ("AgentData", position_agent(&row.agent)),
        ("Vendor", position_vendor(&row.vendor)),
        ("FractionalQuantity", fractional(row)),
        ("GoodCodeData", good_code(row)),
        ("IndustryAttribute", position_industry(&row.industry)),
        (
            "AdditionalAttribute",
            null_if_blank(&row.additional_attribute),
        ),
    ])
}

fn position_agent(agent: &PositionAgent) -> Option<Json> {
    if agent.operation.is_empty() {
        return None;
    }
    Some(object([
        ("PayingAgentOperation", Some(Json::string(&agent.operation))),
        ("PayingAgentPhone", string_list(&agent.paying_agent_phone)),
        (
            "ReceivePaymentsOperatorPhone",
            string_list(&agent.receive_payments_operator_phone),
        ),
        (
            "MoneyTransferOperatorPhone",
            string_list(&agent.money_transfer_operator_phone),
        ),
        (
            "MoneyTransferOperatorName",
            null_if_blank(&agent.money_transfer_operator_name),
        ),
        (
            "MoneyTransferOperatorAddress",
            null_if_blank(&agent.money_transfer_operator_address),
        ),
        (
            "MoneyTransferOperatorVatin",
            null_if_blank(&agent.money_transfer_operator_vatin),
        ),
    ]))
}

fn position_vendor(vendor: &PositionVendor) -> Option<Json> {
    if vendor.name.is_empty() {
        return None;
    }
    Some(object([
        ("Name", Some(Json::string(&vendor.name))),
        ("Phones", string_list(&vendor.phones)),
        ("Vatin", Some(Json::string(&vendor.vatin))),
    ]))
}

fn fractional(row: &Fiscal) -> Option<Json> {
    if row.FractionalQuantityNumerator > 0 && row.FractionalQuantityDenominator > 0 {
        Some(object([
            (
                "Numerator",
                Some(Json::Int(row.FractionalQuantityNumerator)),
            ),
            (
                "Denominator",
                Some(Json::Int(row.FractionalQuantityDenominator)),
            ),
        ]))
    } else {
        None
    }
}

/// Cis — в Barcode как есть, Cis_Base64 — в MarkingCode.
fn good_code(row: &Fiscal) -> Option<Json> {
    group([
        ("GTIN", null_if_blank(&row.GTIN)),
        ("SerialNumber", null_if_blank(&row.SerialNumber)),
        ("CommodityGroup", null_if_blank(&row.CommodityGroup)),
        ("Barcode", null_if_blank(&row.Cis)),
        ("MarkingCode", null_if_blank(&row.Cis_Base64)),
        ("StampType", null_if_blank(&row.StampType)),
    ])
}

fn position_industry(industry: &PositionIndustry) -> Option<Json> {
    if industry.identifier_foiv.is_empty() {
        return None;
    }
    Some(object([
        (
            "IdentifierFoiv",
            Some(Json::string(&industry.identifier_foiv)),
        ),
        ("DocumentDate", null_if_blank(&industry.document_date)),
        ("DocumentNumber", null_if_blank(&industry.document_number)),
        ("AttributeValue", null_if_blank(&industry.attribute_value)),
    ]))
}

fn picture(value: &str, alignment: PictureAlignment) -> Json {
    object([(
        "Picture",
        Some(object([
            ("Value", Some(Json::string(value))),
            ("Alignment", Some(Json::Int(alignment.code()))),
        ])),
    )])
}

fn separator(style: LineStyle) -> Json {
    object([(
        "SeparatorLine",
        Some(object([("lineStyle", Some(Json::Int(style.code())))])),
    )])
}

fn barcode(kind: BarcodeType, value: &str, alignment: Option<PrintAlignment>) -> Json {
    let value_key = if is_base64(value) {
        "ValueBase64"
    } else {
        "Value"
    };
    object([(
        "Barcode",
        Some(object([
            ("Type", Some(Json::string(kind.name()))),
            (value_key, Some(Json::string(value))),
            (
                "Alignment",
                alignment.map(|item| Json::string(item.wire_name())),
            ),
        ])),
    )])
}

/// Цифры штрихкода не считаются Base64: иначе EAN уехал бы в `ValueBase64`.
fn is_base64(value: &str) -> bool {
    if !value.bytes().any(|byte| byte.is_ascii_alphabetic()) {
        return false;
    }
    base64::engine::general_purpose::STANDARD
        .decode(value)
        .is_ok()
}

pub(crate) fn text_line(
    line: &str,
    mut font: Option<PrintFont>,
    mut alignment: Option<PrintAlignment>,
) -> Json {
    let mut barcode_type = None;
    let mut line_style = None;
    let mut has_line_tag = false;
    let mut text = line;
    if let Some(rest) = line.strip_prefix('[')
        && let Some(close) = rest.find(']')
    {
        let tags: Vec<&str> = rest[..close]
            .split(',')
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
            .collect();
        has_line_tag = tags.iter().any(|tag| tag.eq_ignore_ascii_case("line"));
        let mut recognized = has_line_tag;
        for tag in tags {
            if tag.starts_with(|ch: char| ch.is_ascii_digit()) {
                continue;
            }
            if let Some(style) = LineStyle::from_line_tag(tag, has_line_tag) {
                line_style = Some(style);
                recognized = true;
            } else if let Some(kind) = BarcodeType::from_tag(tag) {
                barcode_type = Some(kind);
                recognized = true;
            } else if let Some(parsed) = PrintAlignment::from_tag(tag) {
                alignment = Some(parsed);
                recognized = true;
            } else if let Some(parsed) = PrintFont::from_tag(tag) {
                font = Some(parsed);
                recognized = true;
            }
        }
        if recognized {
            text = &line[close + 2..];
        }
    }

    if has_line_tag || (line_style.is_some() && text.is_empty()) {
        return separator(line_style.unwrap_or(LineStyle::Solid));
    }
    if let Some(kind) = barcode_type {
        return barcode(kind, text.trim(), alignment);
    }
    object([(
        "TextString",
        Some(object([
            ("Text", Some(Json::string(text))),
            ("Font", font.map(|item| Json::string(item.name()))),
            (
                "Alignment",
                alignment.map(|item| Json::string(item.wire_name())),
            ),
        ])),
    )])
}
