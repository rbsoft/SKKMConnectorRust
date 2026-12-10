//! Вызовы Сервера ККМ. Каждый возвращает успех ответа и записывает `Result` в сессию.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

use crate::SkkmConnector;
use crate::answer::{
    read_cash, read_cash_document, read_check_list, read_close_shift, read_device_list,
    read_document, read_fiscal, read_fiscal_sign, read_kkt_info, read_line_length, read_open_shift,
    read_overall, read_ping, read_pool_devices, read_processing_km, read_queue, read_report,
    read_request_km, read_shift_status, read_status, read_task, read_totals, read_verify,
    read_version, take_task_id,
};
use crate::json::{Json, object};
use crate::session::HttpMethod;

const QUERY: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'~');

#[allow(non_snake_case)]
impl SkkmConnector {
    pub fn Ping(&mut self) -> bool {
        self.call(HttpMethod::Get, "ping", None, read_ping)
    }

    pub fn GetVersion(&mut self) -> bool {
        self.call(HttpMethod::Get, "version", None, read_version)
    }

    pub fn GetDeviceList(&mut self) -> bool {
        self.call(HttpMethod::Get, "kkt/list", None, read_device_list)
    }

    /// Кассы пула. Пустой список при успешном ответе — это ошибка: пула нет или в нём никого нет.
    pub fn GetDeviceListByPool(&mut self) -> bool {
        let path = format!("kkt/list/byPool?pool={}", escape(&self.Pool));
        let ok = self.call(HttpMethod::Get, &path, None, read_pool_devices);
        if ok && self.DeviceList.is_empty() {
            self.ErrorCode = 400;
            self.ErrorDescription = "Пул пустой, либо нет такого пула!".to_string();
            return false;
        }
        ok
    }

    pub fn GetKktInfo(&mut self) -> bool {
        self.on_device("kkt", read_kkt_info)
    }

    pub fn GetStatus(&mut self) -> bool {
        self.on_device("kkt/status", read_status)
    }

    pub fn GetShiftStatus(&mut self) -> bool {
        self.on_device("kkt/shift/status", read_shift_status)
    }

    pub fn GetLineLength(&mut self) -> bool {
        self.on_device("kkt/lineLength", read_line_length)
    }

    pub fn GetTotals(&mut self) -> bool {
        self.on_device("kkt/counters/shift", read_totals)
    }

    pub fn GetOverall(&mut self) -> bool {
        self.on_device("kkt/counters/overall", read_overall)
    }

    pub fn OpenShift(&mut self) -> bool {
        self.submit("shift/open", self.check_base_json(), read_open_shift)
    }

    pub fn OpenShiftAsync(&mut self) -> bool {
        self.post_task("shift/open/async")
    }

    pub fn CloseShift(&mut self) -> bool {
        self.submit("shift/z", self.check_base_json(), read_close_shift)
    }

    pub fn CloseShiftAsync(&mut self) -> bool {
        self.post_task("shift/z/async")
    }

    pub fn ReportX(&mut self) -> bool {
        self.submit("shift/x", self.check_base_json(), read_report)
    }

    pub fn ReportXAsync(&mut self) -> bool {
        self.post_task("shift/x/async")
    }

    pub fn ReportSettlement(&mut self) -> bool {
        self.submit("report/settlement", self.check_base_json(), read_report)
    }

    pub fn ReportSettlementAsync(&mut self) -> bool {
        self.post_task("report/settlement/async")
    }

    pub fn PrintCheck(&mut self) -> bool {
        self.submit("check", self.check_body_json(), read_fiscal)
    }

    pub fn PrintCheckAsync(&mut self) -> bool {
        self.post_task_body("check/async", self.check_body_json())
    }

    pub fn PrintCheckCorrection120(&mut self) -> bool {
        self.submit("correction120", self.check_body_json(), read_fiscal)
    }

    pub fn PrintCheckCorrection120Async(&mut self) -> bool {
        self.post_task_body("correction120/async", self.check_body_json())
    }

    pub fn PrintCheckCorrection105(&mut self) -> bool {
        self.submit("correction105", self.correction105_body_json(), read_fiscal)
    }

    pub fn PrintCheckCorrection105Async(&mut self) -> bool {
        self.post_task_body("correction105/async", self.correction105_body_json())
    }

    pub fn CashIn(&mut self) -> bool {
        self.submit("cashin", self.cash_body_json(), read_cash_document)
    }

    pub fn CashInAsync(&mut self) -> bool {
        self.post_task_body("cashin/async", self.cash_body_json())
    }

    pub fn CashOut(&mut self) -> bool {
        self.submit("cashout", self.cash_body_json(), read_cash_document)
    }

    pub fn CashOutAsync(&mut self) -> bool {
        self.post_task_body("cashout/async", self.cash_body_json())
    }

    pub fn OpenCashdrawer(&mut self) -> bool {
        self.submit("cash/open", self.check_base_json(), read_document)
    }

    pub fn GetCash(&mut self) -> bool {
        self.on_device("cash", read_cash)
    }

    pub fn PrintSlip(&mut self) -> bool {
        self.submit("slip", self.slip_body_json(), read_document)
    }

    pub fn PrintSlipAsync(&mut self) -> bool {
        self.post_task_body("slip/async", self.slip_body_json())
    }

    pub fn PrintCheckCopy(&mut self) -> bool {
        let body = object([
            ("DeviceName", Some(Json::string(&self.DeviceName))),
            ("DocId", Some(Json::string(&self.DocId))),
        ])
        .to_request_body();
        self.send(HttpMethod::Post, "check/copy", Some(body))
    }

    pub fn PrintCheckCopyLast(&mut self) -> bool {
        let path = format!("check/copy/last?{}", self.device_query());
        self.send(HttpMethod::Post, &path, None)
    }

    pub fn GetFiscalSign(&mut self) -> bool {
        let path = format!(
            "check/fiscalSign?docNumber={}&{}",
            self.CheckNumber,
            self.device_query()
        );
        self.call(HttpMethod::Get, &path, None, read_fiscal_sign)
    }

    pub fn GetCheck(&mut self) -> bool {
        self.saved("check", read_document)
    }

    pub fn GetCorrection120(&mut self) -> bool {
        self.saved("correction120", read_document)
    }

    pub fn GetCorrection105(&mut self) -> bool {
        self.saved("correction105", read_document)
    }

    pub fn GetOpenShiftResult(&mut self) -> bool {
        self.saved("shift/open", read_document)
    }

    pub fn GetCloseShiftResult(&mut self) -> bool {
        self.saved("shift/z", read_document)
    }

    pub fn GetReportXResult(&mut self) -> bool {
        self.saved("shift/x", read_document)
    }

    pub fn GetReportSettlementResult(&mut self) -> bool {
        self.saved("report/settlement", read_document)
    }

    pub fn GetCashIn(&mut self) -> bool {
        self.saved("cashin", read_cash_document)
    }

    pub fn GetCashOut(&mut self) -> bool {
        self.saved("cashout", read_cash_document)
    }

    pub fn GetSlip(&mut self) -> bool {
        self.saved("slip", read_document)
    }

    pub fn GetCheckList(&mut self) -> bool {
        self.list_read("check/list", read_check_list)
    }

    pub fn GetCorrection120List(&mut self) -> bool {
        self.list_read("correction120/list", read_check_list)
    }

    pub fn GetCorrection105List(&mut self) -> bool {
        self.list_read("correction105/list", read_check_list)
    }

    pub fn GetOpenShiftList(&mut self) -> bool {
        self.list("shift/open/list")
    }

    pub fn GetCloseShiftList(&mut self) -> bool {
        self.list("shift/z/list")
    }

    pub fn GetReportXList(&mut self) -> bool {
        self.list("shift/x/list")
    }

    pub fn GetReportSettlementList(&mut self) -> bool {
        self.list("report/settlement/list")
    }

    pub fn GetCashInList(&mut self) -> bool {
        self.list("cashin/list")
    }

    pub fn GetCashOutList(&mut self) -> bool {
        self.list("cashout/list")
    }

    pub fn GetSlipList(&mut self) -> bool {
        self.list("slip/list")
    }

    pub fn OpenSessionRegistrationKM(&mut self) -> bool {
        self.send(
            HttpMethod::Post,
            "marking/session/open",
            Some(self.device_body()),
        )
    }

    pub fn CloseSessionRegistrationKM(&mut self) -> bool {
        self.send(
            HttpMethod::Post,
            "marking/session/close",
            Some(self.device_body()),
        )
    }

    pub fn RequestKM(&mut self) -> bool {
        self.Guid = uuid::Uuid::new_v4().to_string();
        self.submit(
            "marking/km/request",
            self.request_km_body_json(),
            read_request_km,
        )
    }

    pub fn GetProcessingKMResult(&mut self) -> bool {
        self.on_device("marking/km/result", read_processing_km)
    }

    pub fn ConfirmKM(&mut self) -> bool {
        let body = object([
            ("DeviceName", Some(Json::string(&self.DeviceName))),
            ("GUID", Some(Json::string(&self.Guid))),
            (
                "ConfirmationType",
                Some(Json::Int(self.ConfirmationType.code())),
            ),
        ])
        .to_request_body();
        self.send(HttpMethod::Post, "marking/km/confirm", Some(body))
    }

    pub fn VerifyMarking(&mut self) -> bool {
        self.submit("marking/km/verify", self.codes_body(), read_verify)
    }

    pub fn VerifyMarkingTsPiot(&mut self) -> bool {
        self.submit("marking/km/tspiot/verify", self.codes_body(), read_verify)
    }

    pub fn VerifyMarkingLmcz(&mut self) -> bool {
        self.submit("marking/km/lmcz/verify", self.codes_body(), read_verify)
    }

    pub fn GetTaskStatus(&mut self) -> bool {
        let path = format!("task/status?{}", self.id_query());
        self.call(HttpMethod::Get, &path, None, read_task)
    }

    pub fn GetQueueTask(&mut self) -> bool {
        let path = format!("queue/task?taskId={}", escape(&self.DocId));
        self.call(HttpMethod::Get, &path, None, read_queue)
    }

    fn post_task(&mut self, path: &str) -> bool {
        self.post_task_body(path, self.check_base_json())
    }

    fn post_task_body(&mut self, path: &str, body: String) -> bool {
        self.submit(path, body, take_task_id)
    }

    fn submit(
        &mut self,
        path: &str,
        body: String,
        read: impl FnOnce(&mut Self, &serde_json::Value),
    ) -> bool {
        self.call(HttpMethod::Post, path, Some(body), read)
    }

    fn on_device(
        &mut self,
        path: &str,
        read: impl FnOnce(&mut Self, &serde_json::Value),
    ) -> bool {
        let path = format!("{path}?{}", self.device_query());
        self.call(HttpMethod::Get, &path, None, read)
    }

    fn saved(&mut self, path: &str, read: impl FnOnce(&mut Self, &serde_json::Value)) -> bool {
        let path = format!("{path}?{}", self.id_query());
        self.call(HttpMethod::Get, &path, None, read)
    }

    fn list(&mut self, path: &str) -> bool {
        self.list_read(path, |_, _| {})
    }

    fn list_read(&mut self, path: &str, read: impl FnOnce(&mut Self, &serde_json::Value)) -> bool {
        let path = format!("{path}?{}", self.list_query());
        self.call(HttpMethod::Get, &path, None, read)
    }

    fn device_query(&self) -> String {
        format!("device={}", escape(&self.DeviceName))
    }

    fn id_query(&self) -> String {
        format!("id={}", escape(&self.DocId))
    }

    fn list_query(&self) -> String {
        let mut query = self.device_query();
        if let Some(from) = self.FromDate {
            query.push_str(&format!("&from={}", from.format("%Y-%m-%d")));
        }
        if let Some(to) = self.ToDate {
            query.push_str(&format!("&to={}", to.format("%Y-%m-%d")));
        }
        if self.ShiftNumber > 0 {
            query.push_str(&format!("&shift={}", self.ShiftNumber));
        }
        if let Some(processed) = self.IsProcessed.get() {
            query.push_str(if processed {
                "&isProcessed=true"
            } else {
                "&isProcessed=false"
            });
        }
        query
    }

    fn device_body(&self) -> String {
        object([("DeviceName", Some(Json::string(&self.DeviceName)))]).to_request_body()
    }

    fn codes_body(&self) -> String {
        let codes = self
            .Codes
            .split([',', '\n', '\r'])
            .map(str::trim)
            .filter(|code| !code.is_empty())
            .map(Json::string)
            .collect();
        object([
            ("DeviceName", Some(Json::string(&self.DeviceName))),
            ("Codes", Some(Json::Array(codes))),
        ])
        .to_request_body()
    }
}

fn escape(value: &str) -> String {
    utf8_percent_encode(value, QUERY).to_string()
}
