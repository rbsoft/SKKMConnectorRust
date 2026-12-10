//! Разбор `Result` в поля сессии. Имена полей — как в ответе сервера.

use chrono::{DateTime, NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;

use crate::amount::f64_from_decimal;
use rust_decimal::prelude::ToPrimitive;
use serde_json::Value;

use crate::Show;
use crate::code_mark;
use crate::descriptions::description_for;
use crate::report::cell_text;
use crate::{
    CheckTimeZone, CheckType, CorrectionTypes, Counter, DeviceClass, DeviceListResponse,
    DeviceType, KktLicense, LicenseStatus, LocalModuleStatus, QueueTaskStatus, ReportValue,
    ShiftState, SkkmConnector, TaxSystem,
};

pub(crate) fn read_ping(session: &mut SkkmConnector, result: &Value) {
    session.Product = text(result, "product");
    session.ServerVersion = text(result, "version");
}

pub(crate) fn read_version(session: &mut SkkmConnector, result: &Value) {
    session.ServerVersion = text(result, "ServerVersion");
}

pub(crate) fn read_device_list(session: &mut SkkmConnector, result: &Value) {
    session.DeviceList = items(result)
        .map(|device| DeviceListResponse {
            DeviceName: text(device, "DeviceName"),
            Driver: Show(enum_code(device, "Driver", DeviceType::from_code)),
            Pool: text(device, "Pool"),
            DeviceStatusDescription: text(device, "DeviceStatusDescription"),
        })
        .collect();
}

pub(crate) fn read_pool_devices(session: &mut SkkmConnector, result: &Value) {
    session.DeviceList = items(result)
        .map(|name| DeviceListResponse {
            DeviceName: json_text(name),
            Driver: Show(None),
            Pool: String::new(),
            DeviceStatusDescription: String::new(),
        })
        .collect();
}

pub(crate) fn read_line_length(session: &mut SkkmConnector, result: &Value) {
    session.DeviceLineLength = int(result, "LineLength");
    session.DeviceLineLengthPixels = int(result, "LineLengthPixels");
}

pub(crate) fn read_fiscal_sign(session: &mut SkkmConnector, result: &Value) {
    if session.call_succeeded {
        session.FiscalSign = json_text(result);
    }
}

pub(crate) fn read_open_shift(session: &mut SkkmConnector, result: &Value) {
    read_operation(session, result);
    if let Some(device) = block(result, "deviceInfo") {
        read_device(session, device);
    }
}

pub(crate) fn read_report(session: &mut SkkmConnector, result: &Value) {
    read_operation(session, result);
    read_output(session, result, "outputParameters");
}

pub(crate) fn read_close_shift(session: &mut SkkmConnector, result: &Value) {
    read_operation(session, result);
    session.Counter = read_counters(child(child(result, "overallTotals"), "Counters"));
    read_income(session, child(result, "shiftTotal"));
    if let Some(device) = block(result, "deviceInfo") {
        read_device(session, device);
    }
}

pub(crate) fn read_fiscal(session: &mut SkkmConnector, result: &Value) {
    read_operation(session, result);
    session.FiscalSign = text(result, "fiscalSign");
    session.CheckNumber = int(result, "fiscalNumber");
}

pub(crate) fn read_document(session: &mut SkkmConnector, result: &Value) {
    session.ServerTime = Show(date_opt(result, "Date"));
    session.FiscalDatetime = Show(date_opt(result, "FiscalDate"));
    read_output(session, result, "OutputParameters");
    session.DocId = text(result, "DocId");
    session.FiscalSign = text(result, "FiscalSign");
    session.FnSerialNumber = text(result, "Fn");
    session.TaskType = Show(enum_code(result, "TaskType", CheckType::from_code));
    session.PoolId = text(result, "PoolId");
    session.ResultCode = int(result, "ResultCode");
    session.ResultDescription = text(result, "ResultDescription");
    session.IsProcessed = Show(Some(flag(result, "IsProcessed")));
    session.FnFFDVersion = text(result, "FfdVersion");
    session.DrawerNumber = int(result, "DrawerNumber");
    session.ServerVersion = text(result, "ServerVersion");
    session.FnSaleAddress = text(result, "SaleAddress");
    session.FnSaleLocation = text(result, "SaleLocation");
    let header = child(result, "DocumentHeader");
    read_header(session, header);
    if let Some(device) = block(result, "DeviceInfo") {
        read_device(session, device);
    }
    read_shift_total(session, child(result, "ShiftTotal"));
    if let Some(correction) = block(result, "CorrectionData") {
        session.CorrectionDataType =
            Show(enum_code(correction, "Type", CorrectionTypes::from_code));
        session.CorrectionDataDescription = text(correction, "Description");
        session.CorrectionDataDate = Show(date_opt(correction, "Date"));
        session.CorrectionDataNumber = text(correction, "Number");
    }
    session.ShiftNumber = int_or(result, "ShiftNumber", session.ShiftNumber);
    session.CheckNumber = int_or(result, "DocNumber", session.CheckNumber);
    session.CheckNumberInShift = int_or(result, "DocNumberInShift", session.CheckNumberInShift);
    if present(result, "CashSum") {
        session.CashBalance = decimal(result, "CashSum");
    }
    if present(result, "DeviceName") {
        session.DeviceName = text(result, "DeviceName");
    }
    if present(result, "TerminalId") {
        session.TerminalId = text(result, "TerminalId");
    }
    if present(result, "CashierName") {
        session.CashierName = text(result, "CashierName");
    } else if present(header, "Cashier") {
        session.CashierName = text(header, "Cashier");
    }
    if present(result, "CashierVatin") {
        session.CashierVatin = text(result, "CashierVatin");
    }
    if present(result, "Electronically") {
        session.IsElectronically = flag(result, "Electronically");
    }
    if let Some(tax) = enum_code(result, "TaxType", TaxSystem::from_code)
        .or_else(|| enum_code(result, "TaxVariant", TaxSystem::from_code))
    {
        session.TaxVariant = tax;
    }
    if let Some(payments) = block(result, "Payments") {
        session.Cash = pay(payments, "Cash", "Cash");
        session.ElectronicPayment = pay(payments, "Electronic", "ElectronicPayment");
        session.AdvancePayment = pay(payments, "PrePaid", "AdvancePayment");
        session.Credit = pay(payments, "Credit", "Credit");
        session.CashProvision = pay(payments, "Barter", "CashProvision");
    }
    for name in TAX_NAMES {
        if present(result, name) {
            set_tax(session, name, decimal(result, name));
        }
    }
}

pub(crate) fn read_cash(session: &mut SkkmConnector, result: &Value) {
    session.CashBalance = decimal(result, "Sum");
}

pub(crate) fn read_cash_document(session: &mut SkkmConnector, result: &Value) {
    read_document(session, result);
    session.CashAmount = f64_from_decimal(decimal(result, "Sum"));
}

pub(crate) fn read_kkt_info(session: &mut SkkmConnector, result: &Value) {
    session.ServerVersion = text(result, "ServerVersion");
    if present(result, "Status") {
        read_status(session, child(result, "Status"));
    }
    if let Some(device) = block(result, "Device") {
        read_device(session, device);
    }
    let fn_info = child(result, "Fn");
    session.FnSerialNumber = text(fn_info, "SerialNumber");
    session.RnNumber = text(fn_info, "RnNumber");
    session.FnFnsUrl = text(fn_info, "FnsUrl");
    if let Some(date) = date_opt(fn_info, "ValidityDate") {
        session.FnValidityDate = date.format("%Y-%m-%d").to_string();
    }
    session.OrganizationInfo = text(fn_info, "OrganizationName");
    session.FnVatin = text(fn_info, "Vatin");
    let ofd = child(fn_info, "Ofd");
    session.FnOfdName = text(ofd, "Name");
    session.FnOfdVatin = text(ofd, "Vatin");
    session.FnSaleAddress = text(fn_info, "SaleAddress");
    session.FnSaleLocation = text(fn_info, "SaleLocation");
    let driver = child(result, "Driver");
    session.DriverType = text(driver, "Type");
    session.DriverVersion = text(driver, "Version");
    session.DriverVendor = text(driver, "Vendor");
}

pub(crate) fn read_status(session: &mut SkkmConnector, result: &Value) {
    session.ShiftNumber = int(result, "ShiftNumber");
    session.CheckNumber = int(result, "DocNumber");
    session.CheckNumberInShift = int(result, "DocNumberInShift");
    session.IsShiftOpened = flag(result, "IsShiftOpened");
    session.IsShiftExpired = flag(result, "IsShiftExpired");
    session.ShiftState = Show(Some(if session.IsShiftExpired {
        ShiftState::Expired
    } else if session.IsShiftOpened {
        ShiftState::Opened
    } else {
        ShiftState::Closed
    }));
    session.CashBalance = decimal(result, "CashSum");
    session.TotalSum = decimal(result, "TotalSum");
    session.OpenShiftDate = Show(date_opt(result, "OpenShiftTime"));
    session.ServerTime = Show(date_opt(result, "ComputerTime"));
    session.DeviceTime = Show(date_opt(result, "DeviceTime"));
    session.DeviceLineLength = int(result, "LineLength");
    session.DeviceLineLengthPixels = int(result, "LineLengthPixels");
    session.DeviceIsFiscal = flag(result, "IsFiscal");
    session.IsFnPresent = flag(result, "IsFnPresent");
    session.IsFnError = flag(result, "IsFnError");
    session.IsIsmDisconnected = flag(result, "IsIsmDisconnected");
    session.IsOfdDisconnected = flag(result, "IsOfdDisconnected");
    session.IsDrawerOpened = flag(result, "IsDrawerOpened");
    session.IsCheckPaperPresent = flag(result, "IsCheckPaperPresent");
    session.IsControlPaperPresent = flag(result, "IsControlPaperPresent");
    session.ErrorCodeDescription = text(result, "ErrorCodeDescription");
    if present(result, "ErrorCode") {
        session.ErrorCode = int(result, "ErrorCode");
    }
    session.LicenseStatus = Show(enum_code(result, "LicenseStatus", LicenseStatus::from_code));
    read_warnings(session, result, "Warnings");
    read_backlog(session, result, "Backlog");
}

pub(crate) fn read_shift_status(session: &mut SkkmConnector, result: &Value) {
    session.ShiftNumber = int(result, "ShiftNumber");
    session.CheckNumber = int(result, "CheckNumber");
    session.ShiftState = Show(enum_code(result, "ShiftState", ShiftState::from_code));
    read_backlog(session, result, "Backlog");
}

pub(crate) fn read_totals(session: &mut SkkmConnector, result: &Value) {
    read_shift_total(session, result);
    session.ShiftNumber = int_or(result, "ShiftNumber", session.ShiftNumber);
    if present(result, "CashDrawer") {
        session.CashBalance = decimal(child(result, "CashDrawer"), "Sum");
    }
}

pub(crate) fn read_overall(session: &mut SkkmConnector, result: &Value) {
    let counters = child(result, "Counters");
    session.Counter = read_counters(counters);
    session.NonZeroSum = decimal(child(counters, "Sales"), "Sum");
    if present(result, "CashDrawer") {
        session.CashAmount = f64_from_decimal(decimal(child(result, "CashDrawer"), "Sum"));
    }
}

pub(crate) fn read_task(session: &mut SkkmConnector, result: &Value) {
    session.DateTime = Show(date_opt(result, "Date"));
    session.SentToPrint = Show(enum_code(result, "SentToPrint", QueueTaskStatus::from_code));
    session.NumberInQueue = int(result, "NumberInQueue");
    session.QueueSize = int(result, "QueueSize");
    session.TaskType = Show(enum_code(result, "TaskType", CheckType::from_code));
    session.PoolId = text(result, "PoolId");
    session.ResultCode = int(result, "ResultCode");
    session.ResultDescription = text(result, "ResultDescription");
    let header = child(result, "DocumentHeader");
    read_header(session, header);
    session.DeviceSerialNumber = text(header, "SerialNumber");
    session.FnSerialNumber = text(header, "Fn");
    session.FiscalSign = text_or(result, "FiscalSign", &session.FiscalSign);
    session.CheckNumber = int_or(result, "DocNumber", session.CheckNumber);
    session.ShiftNumber = int_or(result, "ShiftNumber", session.ShiftNumber);
    session.DocId = text_or(result, "DocId", &session.DocId);
    session.DeviceName = text_or(result, "DeviceName", &session.DeviceName);
    if present(header, "Cashier") {
        session.CashierName = text(header, "Cashier");
    }
}

pub(crate) fn read_request_km(session: &mut SkkmConnector, result: &Value) {
    session.IsmConnected = flag(result, "ISMConnected");
    session.FormatChecking = flag(result, "FormatChecking");
    session.Checking = flag(result, "Checking");
    session.CheckingResult = flag(result, "CheckingResult");
    if present(result, "Code") {
        session.ErrorCode = int(result, "Code");
    }
    if present(result, "Description") {
        session.ErrorDescription = text(result, "Description");
    }
}

pub(crate) fn read_processing_km(session: &mut SkkmConnector, result: &Value) {
    session.Guid = text_or(result, "Guid", &session.Guid);
    session.KmResult = flag(result, "Result");
    session.ResultCode = int(result, "ResultCode");
    session.StatusInfo = Show(int_opt(result, "StatusInfo"));
    session.HandleCode = int(result, "HandleCode");
    session.RequestStatus = int(result, "RequestStatus");
    session.CodeMarkInfo = code_mark::from_value(child(result, "CodeMarkInfo"));
}

pub(crate) fn read_verify(session: &mut SkkmConnector, result: &Value) {
    session.MarkingAnswerCode = int(result, "code");
    session.MarkingDescription = text(result, "description");
    session.ReqId = text(result, "reqId");
    session.ReqTimestamp = long(result, "reqTimestamp");
    session.MarkingModuleStatus = Show(enum_code(result, "status", LocalModuleStatus::from_code));
    session.RequiresDownload = flag(result, "requiresDownload");
    session.MarkingLastUpdate = long(result, "lastUpdate");
    session.MarkingLastSync = long(result, "lastSync");
    session.IsCheckedOffline = flag(result, "isCheckedOffline");
    session.MarkingModuleVersion = text(result, "version");
    session.MarkingModuleId = text(result, "inst");
    session.MarkingServiceUrl = text(result, "serviceUrl");
    session.MarkingCodes = items(child(result, "codes"))
        .filter_map(code_mark::from_value)
        .collect();
}

pub(crate) fn take_task_id(session: &mut SkkmConnector, result: &Value) {
    if session.call_succeeded
        && let Some(id) = result.as_str()
    {
        session.DocId = id.to_string();
    }
}

pub(crate) fn read_queue(session: &mut SkkmConnector, result: &Value) {
    session.DocId = text_or(result, "DocId", &session.DocId);
    session.NumberInQueue = int(result, "NumberInQueue");
    session.ResultCode = int(result, "ResultCode");
    session.ResultDescription = text(result, "ResultDescription");
    session.FiscalSign = text_or(result, "FiscalSign", &session.FiscalSign);
    let date = match date_opt(result, "Date") {
        Some(date) => date.format("%d.%m.%Y %H:%M:%S").to_string(),
        None => text(result, "Date"),
    };
    session.ReportValues = vec![
        row("DocId", &text(result, "DocId"), "Идентификатор документа"),
        row(
            "DocState",
            &cell_text("DocState", child(result, "DocState")),
            "Состояние документа",
        ),
        row(
            "QueueState",
            &cell_text("QueueState", child(result, "QueueState")),
            "Состояние очереди",
        ),
        row(
            "NumberInQueue",
            &json_text(child(result, "NumberInQueue")),
            "Позиция задания в очереди на момент запроса",
        ),
        row(
            "ResultCode",
            &json_text(child(result, "ResultCode")),
            "Код результата",
        ),
        row(
            "ResultDescription",
            &text(result, "ResultDescription"),
            "Описание результата",
        ),
        row(
            "Date",
            &date,
            "Дата и время последнего изменения статуса задачи",
        ),
        row(
            "FiscalSign",
            &text(result, "FiscalSign"),
            "Фискальный признак документа",
        ),
        row(
            "PrintStatusDescription",
            &text(result, "PrintStatusDescription"),
            "Описание текущего этапа обработки задания",
        ),
    ];
}

pub(crate) fn read_check_list(session: &mut SkkmConnector, result: &Value) {
    let Some(checks) = result.as_array() else {
        return;
    };
    let mut rows = Vec::new();
    for (index, check) in checks.iter().enumerate() {
        rows.push(ReportValue {
            key: format!("Чек {}", index + 1),
            value: String::new(),
            description: String::new(),
        });
        let Some(fields) = check.as_object() else {
            continue;
        };
        for (name, value) in fields {
            rows.push(ReportValue {
                value: cell_text(name, value),
                description: description_for(name).to_string(),
                key: name.clone(),
            });
        }
    }
    session.ReportValues = rows;
}

fn row(key: &str, value: &str, description: &str) -> ReportValue {
    ReportValue {
        key: key.to_string(),
        value: value.to_string(),
        description: description.to_string(),
    }
}

fn read_operation(session: &mut SkkmConnector, result: &Value) {
    session.DocId = text(result, "docId");
    session.ShiftNumber = int(result, "shiftNumber");
    session.FnSerialNumber = text(result, "fnNumber");
    session.RnNumber = text(result, "rnNumber");
    session.FnFnsUrl = text(result, "fnsUrl");
    session.ServerTime = Show(date_opt(result, "datetime"));
    session.FiscalDatetime = Show(date_opt(result, "fiscalDatetime"));
}

fn read_output(session: &mut SkkmConnector, result: &Value, name: &str) {
    if !present(result, name) {
        return;
    }
    let output = child(result, name);
    if let Some(state) = enum_code(output, "ShiftState", ShiftState::from_code) {
        session.ShiftState = Show(Some(state));
    }
    session.ShiftNumber = int_or(output, "ShiftNumber", session.ShiftNumber);
    session.CheckNumber = int_or(output, "CheckNumber", session.CheckNumber);
    session.LastCheckNumber = int_or(output, "CheckNumber", session.LastCheckNumber);
    session.NumberOfChecks = int_or(output, "NumberOfChecks", session.NumberOfChecks);
    session.NumberOfDocuments = int_or(output, "NumberOfDocuments", session.NumberOfDocuments);
    session.DocumentsCounter = int(output, "DocumentsCounter");
    session.DateTime = Show(date_opt(output, "DateTime"));
    session.ShiftClosingCheckNumber = int_or(
        output,
        "ShiftClosingCheckNumber",
        session.ShiftClosingCheckNumber,
    );
    session.ResourcesFn = int_or(output, "ResourcesFn", session.ResourcesFn);
    session.FnValidityDate = text_or(output, "FnValidityDate", &session.FnValidityDate);
    session.CashBalance = decimal(output, "CashBalance");
    read_backlog(session, output, "Backlog");
    if present(output, "FnWarnings") {
        read_warnings(session, output, "FnWarnings");
    } else {
        read_warnings(session, output, "Warnings");
    }
}

fn read_header(session: &mut SkkmConnector, header: &Value) {
    session.OrganizationInfo = text(header, "OrganizationInfo");
    session.FnVatin = text(header, "Vatin");
    session.RnNumber = text(header, "RnNumber");
    session.FnFnsUrl = text(header, "FnsUrl");
    session.FnOfdName = text(header, "OfdOrganizationName");
    session.FnOfdVatin = text(header, "OfdVatin");
}

fn read_device(session: &mut SkkmConnector, device: &Value) {
    session.DeviceModel = text(device, "Model");
    session.DeviceSerialNumber = text(device, "SerialNumber");
    session.DeviceFirmwareVersion = text(device, "FirmwareVersion");
    session.DeviceConfigurationVersion = text(device, "ConfigurationVersion");
    session.DeviceFfdVersion = text(device, "FfdVersion");
    session.DeviceFnFfdVersion = text(device, "FnFfdVersion");
    session.DeviceClass = Show(enum_code(device, "DeviceClass", DeviceClass::from_code));
    session.DeviceTimeZone = Show(enum_code(device, "TimeZone", CheckTimeZone::from_code));
    session.DeviceIsFiscal = flag(device, "IsFiscal");
    session.KktLicenses = items(child(device, "KktLicenses"))
        .map(|license| KktLicense {
            Number: int(license, "Number"),
            Name: text(license, "Name"),
            ValidFrom: Show(date_opt(license, "ValidFrom")),
            ValidUntil: Show(date_opt(license, "ValidUntil")),
            UnitVersion: text(license, "UnitVersion"),
            Description: text(license, "Description"),
            IsActive: flag(license, "IsActive"),
        })
        .collect();
    session.DeviceLineLength = int_or(device, "LineLength", session.DeviceLineLength);
    session.DeviceLineLengthPixels =
        int_or(device, "LineLengthPixels", session.DeviceLineLengthPixels);
}

fn read_warnings(session: &mut SkkmConnector, result: &Value, name: &str) {
    let Some(warnings) = block(result, name) else {
        return;
    };
    session.FnWarningsIsCriticalError = flag(warnings, "CriticalError");
    session.FnWarningsIsMemoryOverflow = flag(warnings, "MemoryOverflow");
    session.FnWarningsIsNeedReplacement = flag(warnings, "NeedReplacement");
    session.FnWarningsIsOfdTimeout = flag(warnings, "OfdTimeout");
    session.FnWarningsIsResourceExhausted = flag(warnings, "ResourceExhausted");
}

fn read_backlog(session: &mut SkkmConnector, result: &Value, name: &str) {
    let Some(backlog) = block(result, name) else {
        return;
    };
    session.BacklogDocumentsCounter = long(backlog, "DocumentsCounter");
    session.BacklogDocumentFirstNumber = long(backlog, "DocumentFirstNumber");
    session.BacklogDocumentFirstDateTime = Show(date_opt(backlog, "DocumentFirstDateTime"));
}

fn read_shift_total(session: &mut SkkmConnector, total: &Value) {
    session.Counter = read_counters(child(total, "Counters"));
    read_income(session, total);
}

fn read_income(session: &mut SkkmConnector, total: &Value) {
    let income = child(total, "ShiftIncome");
    let outcome = child(total, "ShiftOutcome");
    session.ShiftIncomeSum = decimal(income, "Sum");
    session.ShiftIncomeCount = int(income, "Count");
    session.ShiftOutcomeSum = decimal(outcome, "Sum");
    session.ShiftOutcomeCount = int(outcome, "Count");
}

fn read_counters(counters: &Value) -> Vec<Counter> {
    [
        ("Приход", "Sales", "SalesCorrection"),
        ("Возврат прихода", "SalesReturn", "SalesReturnCorrection"),
        ("Расход", "Purchases", "PurchasesCorrection"),
        (
            "Возврат расхода",
            "PurchasesReturn",
            "PurchasesReturnCorrection",
        ),
    ]
    .into_iter()
    .filter_map(|(operation, data_name, correction_name)| {
        counter(counters, operation, data_name, correction_name)
    })
    .collect()
}

fn counter(
    counters: &Value,
    operation: &str,
    data_name: &str,
    correction_name: &str,
) -> Option<Counter> {
    if !present(counters, data_name) && !present(counters, correction_name) {
        return None;
    }
    let data = child(counters, data_name);
    let correction = child(counters, correction_name);
    let discount = if present(correction, "Discount") {
        child(correction, "Discount")
    } else {
        child(data, "Discount")
    };
    let adding = if present(correction, "Adding") {
        child(correction, "Adding")
    } else {
        child(data, "Adding")
    };
    let payments = child(data, "Payments");
    Some(Counter {
        Operation: operation.to_string(),
        Count: int(data, "Count"),
        Sum: decimal(data, "Sum"),
        SalesCorrectionCount: int(correction, "Count"),
        SalesCorrectionSum: decimal(correction, "Sum"),
        Cash: decimal(payments, "Cash"),
        Electronically: decimal(payments, "Electronically"),
        Prepaid: decimal(payments, "Prepaid"),
        Credit: decimal(payments, "Credit"),
        Barter: decimal(payments, "Barter"),
        DiscountSum: decimal(discount, "Sum"),
        DiscountCount: int(discount, "Count"),
        AddingSum: decimal(adding, "Sum"),
        AddingCount: int(adding, "Count"),
    })
}

const TAX_NAMES: &[&str] = &[
    "TaxSumNone",
    "TaxSum0",
    "TaxSum5",
    "TaxSum7",
    "TaxSum10",
    "TaxSum18",
    "TaxSum20",
    "TaxSum22",
    "TaxSum105",
    "TaxSum107",
    "TaxSum110",
    "TaxSum118",
    "TaxSum120",
    "TaxSum122",
];

fn set_tax(session: &mut SkkmConnector, name: &str, value: Decimal) {
    let slot = match name {
        "TaxSumNone" => &mut session.SumTaxNone,
        "TaxSum0" => &mut session.SumTax0,
        "TaxSum5" => &mut session.SumTax5,
        "TaxSum7" => &mut session.SumTax7,
        "TaxSum10" => &mut session.SumTax10,
        "TaxSum18" => &mut session.SumTax18,
        "TaxSum20" => &mut session.SumTax20,
        "TaxSum22" => &mut session.SumTax22,
        "TaxSum105" => &mut session.SumTax105,
        "TaxSum107" => &mut session.SumTax107,
        "TaxSum110" => &mut session.SumTax110,
        "TaxSum118" => &mut session.SumTax118,
        "TaxSum120" => &mut session.SumTax120,
        "TaxSum122" => &mut session.SumTax122,
        _ => return,
    };
    *slot = Some(f64_from_decimal(value));
}

fn pay(payments: &Value, stored: &str, request: &str) -> f64 {
    if present(payments, stored) {
        f64_from_decimal(decimal(payments, stored))
    } else {
        f64_from_decimal(decimal(payments, request))
    }
}

fn child<'a>(value: &'a Value, name: &str) -> &'a Value {
    block(value, name).unwrap_or(&Value::Null)
}

fn block<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
    field(value, name).filter(|item| !item.is_null())
}

fn present(value: &Value, name: &str) -> bool {
    block(value, name).is_some()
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

fn items(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

fn text(value: &Value, name: &str) -> String {
    field(value, name).map(json_text).unwrap_or_default()
}

fn text_or(value: &Value, name: &str, current: &str) -> String {
    let text = text(value, name);
    if text.is_empty() {
        current.to_string()
    } else {
        text
    }
}

fn json_text(value: &Value) -> String {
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

fn int(value: &Value, name: &str) -> i32 {
    field(value, name)
        .and_then(truncated)
        .and_then(|number| i32::try_from(number).ok())
        .unwrap_or(0)
}

fn int_or(value: &Value, name: &str, current: i32) -> i32 {
    let number = int(value, name);
    if number > 0 { number } else { current }
}

fn int_opt(value: &Value, name: &str) -> Option<i32> {
    let item = field(value, name)?;
    if !item.is_number() {
        return None;
    }
    truncated(item).and_then(|number| i32::try_from(number).ok())
}

fn long(value: &Value, name: &str) -> i64 {
    field(value, name).and_then(truncated).unwrap_or(0)
}

fn decimal(value: &Value, name: &str) -> Decimal {
    field(value, name).map(as_decimal).unwrap_or_default()
}

fn as_decimal(value: &Value) -> Decimal {
    match value {
        Value::Number(number) => number.to_string().parse().unwrap_or_default(),
        Value::String(text) => text.parse().unwrap_or_default(),
        _ => Decimal::ZERO,
    }
}

fn enum_code<T>(value: &Value, name: &str, decode: impl Fn(i32) -> Option<T>) -> Option<T> {
    let number = integer_code(field(value, name)?)?;
    decode(i32::try_from(number).ok()?)
}

/// Целое из числа JSON или из его текста. `12.5` отсекается до 12, как `(int)` в C#.
fn truncated(value: &Value) -> Option<i64> {
    let number = match value {
        Value::Number(number) => number.to_string().parse::<Decimal>().ok()?,
        Value::String(text) => text.trim().parse::<Decimal>().ok()?,
        _ => return None,
    };
    number.trunc().to_i64()
}

/// Код перечисления: целое число или его текст. Дробное значение кодом не считается.
fn integer_code(value: &Value) -> Option<i64> {
    match value {
        Value::Number(number) => number.as_i64(),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

fn date_opt(value: &Value, name: &str) -> Option<NaiveDateTime> {
    let text = text(value, name);
    if text.is_empty() {
        return None;
    }
    parse_date(&text)
}

fn parse_date(text: &str) -> Option<NaiveDateTime> {
    const WITH_TIME: &[&str] = &[
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y%m%d%H%M%S",
    ];
    for format in WITH_TIME {
        if let Ok(date) = NaiveDateTime::parse_from_str(text, format) {
            return Some(date);
        }
    }
    if let Ok(date) = NaiveDate::parse_from_str(text, "%Y-%m-%d") {
        return date.and_hms_opt(0, 0, 0);
    }
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|date| date.naive_local())
}
