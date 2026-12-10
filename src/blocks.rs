//! Блоки чека. Каждый пишет свой кусок JSON и сам решает, уходить ли ему в запрос.

use crate::json::{Json, group, null_if_blank, object, string_list};
use crate::{ElectronicPaymentMethod, KmConfirmationType, MarkingPlannedStatus, MeasureOfQuantity};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cashier {
    pub name: String,
    pub vatin: String,
}

impl Cashier {
    pub(crate) fn json(&self) -> Json {
        object([
            ("Name", Some(Json::string(self.name.trim()))),
            ("Vatin", Some(Json::string(self.vatin.trim()))),
        ])
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Customer {
    pub info: String,
    pub vatin: String,
    pub email: String,
    pub phone: String,
    pub date_of_birth: String,
    pub citizenship: String,
    pub document_type_code: String,
    pub document_data: String,
    pub address: String,
}

impl Customer {
    pub(crate) fn json(&self) -> Option<Json> {
        // Непустой блок: пустые поля уходят как "", не выкидываются.
        group([
            ("Info", Some(Json::string(&self.info))),
            ("Vatin", Some(Json::string(&self.vatin))),
            ("Email", Some(Json::string(&self.email))),
            ("Phone", Some(Json::string(&self.phone))),
            ("DateOfBirth", Some(Json::string(&self.date_of_birth))),
            ("Citizenship", Some(Json::string(&self.citizenship))),
            (
                "DocumentTypeCode",
                Some(Json::string(&self.document_type_code)),
            ),
            ("DocumentData", Some(Json::string(&self.document_data))),
            ("Address", Some(Json::string(&self.address))),
        ])
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Payments {
    pub cash: f64,
    pub electronic: f64,
    pub advance: f64,
    pub credit: f64,
    pub provision: f64,
}

impl Payments {
    pub(crate) fn json(&self) -> Json {
        object([
            ("Cash", Some(Json::amount(self.cash))),
            (
                "ElectronicPayment",
                Some(Json::amount(self.electronic)),
            ),
            (
                "AdvancePayment",
                Some(Json::amount(self.advance)),
            ),
            ("Credit", Some(Json::amount(self.credit))),
            (
                "CashProvision",
                Some(Json::amount(self.provision)),
            ),
        ])
    }
}

#[derive(Debug, Clone, PartialEq)]
#[allow(non_snake_case)]
pub struct ElectronicPayment {
    pub Amount: f64,
    pub PaymentMethod: Option<ElectronicPaymentMethod>,
    pub Identifiers: String,
    pub AdditionalInformation: String,
}

impl ElectronicPayment {
    pub(crate) fn json(&self) -> Json {
        object([
            ("Amount", Some(Json::amount(self.Amount))),
            (
                "PaymentMethod",
                self.PaymentMethod.map(|method| Json::Int(method.code())),
            ),
            ("Identifiers", null_if_blank(&self.Identifiers)),
            (
                "AdditionalInformation",
                null_if_blank(&self.AdditionalInformation),
            ),
        ])
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IndustryAttribute {
    pub identifier_foiv: String,
    pub document_date: String,
    pub document_number: String,
    pub attribute_value: String,
}

impl IndustryAttribute {
    pub(crate) fn json(&self) -> Option<Json> {
        group([
            ("IdentifierFoiv", Some(Json::string(&self.identifier_foiv))),
            ("DocumentDate", Some(Json::string(&self.document_date))),
            ("DocumentNumber", Some(Json::string(&self.document_number))),
            ("AttributeValue", null_if_blank(&self.attribute_value)),
        ])
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UserAttribute {
    pub name: String,
    pub value: String,
}

impl UserAttribute {
    pub(crate) fn json(&self) -> Option<Json> {
        group([
            ("Name", Some(Json::string(&self.name))),
            ("Value", Some(Json::string(&self.value))),
        ])
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OperationalAttribute {
    pub date_time: String,
    pub operation_id: Option<i32>,
    pub data: String,
}

impl OperationalAttribute {
    pub(crate) fn json(&self) -> Option<Json> {
        group([
            ("DateTime", Some(Json::string(&self.date_time))),
            ("OperationId", self.operation_id.map(Json::Int)),
            ("OperationData", Some(Json::string(&self.data))),
        ])
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AgentData {
    pub operation: String,
    pub paying_agent_phone: Vec<String>,
    pub receive_payments_operator_phone: Vec<String>,
    pub money_transfer_operator_phone: Vec<String>,
    pub money_transfer_operator_name: String,
    pub money_transfer_operator_address: String,
    pub money_transfer_operator_vatin: String,
}

impl AgentData {
    pub(crate) fn json(&self) -> Option<Json> {
        group([
            ("PayingAgentOperation", Some(Json::string(&self.operation))),
            ("PayingAgentPhone", string_list(&self.paying_agent_phone)),
            (
                "ReceivePaymentsOperatorPhone",
                string_list(&self.receive_payments_operator_phone),
            ),
            (
                "MoneyTransferOperatorPhone",
                string_list(&self.money_transfer_operator_phone),
            ),
            (
                "MoneyTransferOperatorName",
                Some(Json::string(&self.money_transfer_operator_name)),
            ),
            (
                "MoneyTransferOperatorAddress",
                null_if_blank(&self.money_transfer_operator_address),
            ),
            (
                "MoneyTransferOperatorVatin",
                Some(Json::string(&self.money_transfer_operator_vatin)),
            ),
        ])
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Vendor {
    pub name: String,
    pub phones: Vec<String>,
    pub vatin: String,
}

impl Vendor {
    pub(crate) fn json(&self) -> Option<Json> {
        group([
            ("Name", Some(Json::string(&self.name))),
            ("Phones", string_list(&self.phones)),
            ("Vatin", Some(Json::string(&self.vatin))),
        ])
    }
}

/// Суммы НДС чека коррекции ФФД 1.05. `None` в JSON не входит.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TaxSums {
    pub none: Option<f64>,
    pub vat0: Option<f64>,
    pub vat5: Option<f64>,
    pub vat7: Option<f64>,
    pub vat10: Option<f64>,
    pub vat18: Option<f64>,
    pub vat20: Option<f64>,
    pub vat22: Option<f64>,
    pub vat105: Option<f64>,
    pub vat107: Option<f64>,
    pub vat110: Option<f64>,
    pub vat118: Option<f64>,
    pub vat120: Option<f64>,
    pub vat122: Option<f64>,
}

impl TaxSums {
    pub(crate) fn fields(&self) -> [(&'static str, Option<Json>); 14] {
        let dec = |value: f64| Json::amount(value);
        [
            ("SumTaxNone", self.none.map(dec)),
            ("SumTax0", self.vat0.map(dec)),
            ("SumTax5", self.vat5.map(dec)),
            ("SumTax7", self.vat7.map(dec)),
            ("SumTax10", self.vat10.map(dec)),
            ("SumTax18", self.vat18.map(dec)),
            ("SumTax20", self.vat20.map(dec)),
            ("SumTax22", self.vat22.map(dec)),
            ("SumTax105", self.vat105.map(dec)),
            ("SumTax107", self.vat107.map(dec)),
            ("SumTax110", self.vat110.map(dec)),
            ("SumTax118", self.vat118.map(dec)),
            ("SumTax120", self.vat120.map(dec)),
            ("SumTax122", self.vat122.map(dec)),
        ]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Marking {
    pub code: String,
    pub planned_status: MarkingPlannedStatus,
    pub quantity: f64,
    pub measure: MeasureOfQuantity,
    pub numerator: i32,
    pub denominator: i32,
    pub not_send_to_server: bool,
    pub wait_for_result: bool,
    pub guid: String,
    pub confirmation: KmConfirmationType,
    pub codes: String,
}

impl Default for Marking {
    fn default() -> Self {
        Self {
            code: String::new(),
            planned_status: MarkingPlannedStatus::Sold,
            quantity: 1.0,
            measure: MeasureOfQuantity::Piece,
            numerator: 0,
            denominator: 0,
            not_send_to_server: false,
            wait_for_result: false,
            guid: String::new(),
            confirmation: KmConfirmationType::Included,
            codes: String::new(),
        }
    }
}

impl Marking {
    pub(crate) fn json(&self) -> Json {
        object([
            ("Guid", Some(Json::string(&self.guid))),
            ("NotSendToServer", Some(Json::Bool(self.not_send_to_server))),
            ("WaitForResult", Some(Json::Bool(self.wait_for_result))),
            ("MarkingCode", Some(Json::string(&self.code))),
            ("PlannedStatus", Some(Json::Int(self.planned_status.code()))),
            ("Quantity", Some(Json::amount(self.quantity))),
            ("MeasureOfQuantity", Some(Json::Int(self.measure.code()))),
            (
                "FractionalQuantityNumerator",
                Some(Json::Int(self.numerator)),
            ),
            (
                "FractionalQuantityDenominator",
                Some(Json::Int(self.denominator)),
            ),
        ])
    }
}
