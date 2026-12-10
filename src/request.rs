//! Сборка тел POST из блоков сессии.

use crate::json::{Json, format_date, group, merge, null_if_blank, object};
use crate::line::{position_nodes, text_line};
use crate::{
    AgentData, Cashier, Customer, IndustryAttribute, Marking, OperationalAttribute, Payments,
    SkkmConnector, TaxSums, UserAttribute, Vendor,
};

impl SkkmConnector {
    pub(crate) fn check_body_json(&self) -> String {
        self.check_body().to_request_body()
    }

    pub(crate) fn correction105_body_json(&self) -> String {
        self.correction105_body().to_request_body()
    }

    pub(crate) fn slip_body_json(&self) -> String {
        self.slip_body().to_request_body()
    }

    pub(crate) fn cash_body_json(&self) -> String {
        self.cash_body().to_request_body()
    }

    pub(crate) fn request_km_body_json(&self) -> String {
        self.request_km_body().to_request_body()
    }

    pub(crate) fn check_base_json(&self) -> String {
        self.check_base().to_request_body()
    }

    fn check_base(&self) -> Json {
        object([
            ("DeviceName", Some(Json::string(&self.DeviceName))),
            ("Cashier", Some(self.cashier_json())),
        ])
    }

    fn check_body(&self) -> Json {
        let positions = self
            .positions
            .as_slice()
            .iter()
            .flat_map(position_nodes)
            .collect();
        let payments = self
            .electronic_payments
            .iter()
            .map(|payment| payment.json())
            .collect();
        merge(
            self.check_base(),
            [
                ("PaymentType", Some(Json::Int(self.PaymentType.code()))),
                ("TaxVariant", Some(Json::Int(self.TaxVariant.code()))),
                ("CorrectionData", self.correction_json()),
                ("Customer", self.customer_json()),
                ("SaleLocation", Some(Json::string(&self.SaleLocation))),
                ("SaleAddress", Some(Json::string(&self.SaleAddress))),
                ("SenderEmail", Some(Json::string(&self.SenderEmail))),
                ("OperationOnline", Some(Json::Bool(self.IsOperationOnline))),
                ("IndustryAttribute", self.industry_json()),
                ("UserAttribute", self.user_json()),
                ("OperationalAttribute", self.operational_json()),
                (
                    "ElectronicPaymentInfo",
                    (!self.electronic_payments.is_empty()).then_some(Json::Array(payments)),
                ),
                ("Electronically", Some(Json::Bool(self.IsElectronically))),
                (
                    "TimeZone",
                    self.TimeZone.get().map(|zone| Json::Int(zone.code())),
                ),
                ("TextBefore", Some(Json::string(&self.TextBefore))),
                ("TextAfter", Some(Json::string(&self.TextAfter))),
                (
                    "AdditionalAttribute",
                    null_if_blank(&self.AdditionalAttribute),
                ),
                (
                    "AgentSign",
                    self.AgentSign.get().map(|sign| Json::Int(sign.code())),
                ),
                ("AgentData", self.agent_json()),
                ("Vendor", self.vendor_json()),
                ("Payments", Some(self.payments_json())),
                ("Positions", Some(Json::Array(positions))),
            ],
        )
    }

    fn correction105_body(&self) -> Json {
        merge(
            merge(
                self.check_base(),
                [
                    (
                        "DocId",
                        (!self.doc_id_from_response && !self.DocId.is_empty())
                            .then(|| Json::string(&self.DocId)),
                    ),
                    ("PaymentType", Some(Json::Int(self.PaymentType.code()))),
                    ("TaxVariant", Some(Json::Int(self.TaxVariant.code()))),
                    ("Customer", self.customer_json()),
                    (
                        "AdditionalAttribute",
                        null_if_blank(&self.AdditionalAttribute),
                    ),
                    ("CorrectionData", self.correction_json()),
                    ("Payments", Some(self.payments_json())),
                ],
            ),
            self.tax_fields(),
        )
    }

    fn slip_body(&self) -> Json {
        let mut lines = Vec::new();
        if !self.Text.is_empty() {
            for line in self.Text.replace("\r\n", "\n").split('\n') {
                lines.push(text_line(line, None, None));
            }
        }
        for row in self.positions.as_slice() {
            if !matches!(row, crate::Position::Fiscal(_)) {
                lines.extend(position_nodes(row));
            }
        }
        object([
            ("DeviceName", Some(Json::string(&self.DeviceName))),
            ("Positions", Some(Json::Array(lines))),
        ])
    }

    fn cash_body(&self) -> Json {
        merge(
            self.check_base(),
            [("Sum", Some(Json::amount(self.CashAmount)))],
        )
    }

    fn request_km_body(&self) -> Json {
        object([
            ("DeviceName", Some(Json::string(&self.DeviceName))),
            ("RequestKM", Some(self.marking_json())),
        ])
    }

    fn correction_json(&self) -> Option<Json> {
        group([
            (
                "Type",
                self.CorrectionDataType
                    .get()
                    .map(|kind| Json::Int(kind.code())),
            ),
            (
                "Description",
                Some(Json::string(&self.CorrectionDataDescription)),
            ),
            (
                "Date",
                self.CorrectionDataDate
                    .get()
                    .map(|date| Json::string(format_date(date))),
            ),
            ("Number", Some(Json::string(&self.CorrectionDataNumber))),
        ])
    }

    fn cashier_json(&self) -> Json {
        Cashier {
            name: self.CashierName.clone(),
            vatin: self.CashierVatin.clone(),
        }
        .json()
    }

    fn customer_json(&self) -> Option<Json> {
        Customer {
            info: self.CustomerInfo.clone(),
            vatin: self.CustomerVatin.clone(),
            email: self.CustomerEmail.clone(),
            phone: self.CustomerPhone.clone(),
            date_of_birth: self.CustomerDateOfBirth.clone(),
            citizenship: self.CustomerCitizenship.clone(),
            document_type_code: self.CustomerDocumentTypeCode.clone(),
            document_data: self.CustomerDocumentData.clone(),
            address: self.CustomerAddress.clone(),
        }
        .json()
    }

    fn industry_json(&self) -> Option<Json> {
        IndustryAttribute {
            identifier_foiv: self.IndustryAttributeIdentifierFoiv.clone(),
            document_date: self.IndustryAttributeDocumentDate.clone(),
            document_number: self.IndustryAttributeDocumentNumber.clone(),
            attribute_value: self.IndustryAttributeAttributeValue.clone(),
        }
        .json()
    }

    fn user_json(&self) -> Option<Json> {
        UserAttribute {
            name: self.UserAttributeName.clone(),
            value: self.UserAttributeValue.clone(),
        }
        .json()
    }

    fn operational_json(&self) -> Option<Json> {
        OperationalAttribute {
            date_time: self.OperationalAttributeDateTime.clone(),
            operation_id: self.OperationalAttributeOperationID,
            data: self.OperationalAttributeOperationData.clone(),
        }
        .json()
    }

    fn agent_json(&self) -> Option<Json> {
        AgentData {
            operation: self.PayingAgentOperation.clone(),
            paying_agent_phone: self.PayingAgentPhone.clone(),
            receive_payments_operator_phone: self.ReceivePaymentsOperatorPhone.clone(),
            money_transfer_operator_phone: self.MoneyTransferOperatorPhone.clone(),
            money_transfer_operator_name: self.MoneyTransferOperatorName.clone(),
            money_transfer_operator_address: self.MoneyTransferOperatorAddress.clone(),
            money_transfer_operator_vatin: self.MoneyTransferOperatorVatin.clone(),
        }
        .json()
    }

    fn vendor_json(&self) -> Option<Json> {
        Vendor {
            name: self.VendorDataName.clone(),
            phones: self.VendorDataPhones.clone(),
            vatin: self.VendorDataVatin.clone(),
        }
        .json()
    }

    fn payments_json(&self) -> Json {
        Payments {
            cash: self.Cash,
            electronic: self.ElectronicPayment,
            advance: self.AdvancePayment,
            credit: self.Credit,
            provision: self.CashProvision,
        }
        .json()
    }

    fn tax_fields(&self) -> [(&'static str, Option<Json>); 14] {
        TaxSums {
            none: self.SumTaxNone,
            vat0: self.SumTax0,
            vat5: self.SumTax5,
            vat7: self.SumTax7,
            vat10: self.SumTax10,
            vat18: self.SumTax18,
            vat20: self.SumTax20,
            vat22: self.SumTax22,
            vat105: self.SumTax105,
            vat107: self.SumTax107,
            vat110: self.SumTax110,
            vat118: self.SumTax118,
            vat120: self.SumTax120,
            vat122: self.SumTax122,
        }
        .fields()
    }

    fn marking_json(&self) -> Json {
        Marking {
            code: self.MarkingCode.clone(),
            planned_status: self.PlannedStatus,
            quantity: self.Quantity,
            measure: self.MeasureOfQuantity,
            numerator: self.FractionalQuantityNumerator,
            denominator: self.FractionalQuantityDenominator,
            not_send_to_server: self.NotSendToServer,
            wait_for_result: self.WaitForResult,
            guid: self.Guid.clone(),
            confirmation: self.ConfirmationType,
            codes: self.Codes.clone(),
        }
        .json()
    }
}
