//! Связь с Сервером ККМ: адрес, ключ, один текущий запрос и его отмена.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use serde_json::Value;
use tokio::sync::oneshot;

use crate::SkkmConnector;
use crate::report;

/// Метод запроса к серверу.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
}

/// Ручка отмены. Её можно держать в другом потоке, пока `send` выполняется.
#[derive(Clone, Debug)]
pub struct Canceller {
    flight: Arc<Mutex<Option<oneshot::Sender<()>>>>,
}

impl Canceller {
    /// Отменяет текущий запрос. Если запроса нет, ничего не делает.
    pub fn cancel(&self) {
        if let Some(cancel) = self.flight.lock().expect("слот отмены").take() {
            let _ = cancel.send(());
        }
    }
}

#[derive(Debug)]
pub(crate) struct Link {
    http: OnceLock<reqwest::Client>,
    runtime: OnceLock<tokio::runtime::Runtime>,
    flight: Arc<Mutex<Option<oneshot::Sender<()>>>>,
    closed: AtomicBool,
}

impl Link {
    pub(crate) fn new() -> Self {
        Self {
            http: OnceLock::new(),
            runtime: OnceLock::new(),
            flight: Arc::new(Mutex::new(None)),
            closed: AtomicBool::new(false),
        }
    }
}

struct ReleaseFlight(Arc<Mutex<Option<oneshot::Sender<()>>>>);

impl Drop for ReleaseFlight {
    fn drop(&mut self) {
        *self.0.lock().expect("слот отмены") = None;
    }
}

impl SkkmConnector {
    /// Ручка, которой можно отменить запрос из другого потока.
    pub fn canceller(&self) -> Canceller {
        Canceller {
            flight: Arc::clone(&self.link.flight),
        }
    }

    /// Отменяет текущий запрос.
    pub fn cancel(&self) {
        self.canceller().cancel();
    }

    /// Закрывает сессию и отменяет текущий запрос. Дальше `send` возвращает ошибку.
    pub fn close(&self) {
        self.link.closed.store(true, Ordering::Release);
        self.cancel();
    }

    /// Запрос к `/PrintService/api/v4/{path}`.
    /// `true` — в ответе `Success`. Код и текст ошибки остаются в сессии.
    /// Таблица `report_values` заполняется из поля `Result`.
    pub fn send(&mut self, method: HttpMethod, path: &str, body: Option<String>) -> bool {
        self.call(method, path, body, |_, _| {})
    }

    /// Запрос, таблица `Result`, затем разбор этого `Result` в поля сессии.
    pub(crate) fn call(
        &mut self,
        method: HttpMethod,
        path: &str,
        body: Option<String>,
        read: impl FnOnce(&mut Self, &Value),
    ) -> bool {
        let outcome = self.transmit(method, path, body);
        self.reset_output();
        match outcome {
            Outcome::Done {
                success,
                code,
                description,
                result,
            } => {
                self.ErrorCode = code;
                self.ErrorDescription = description;
                self.call_succeeded = success;
                if let Some(result) = result
                    && !result.is_null()
                {
                    self.ReportValues = report::from_result(&result);
                    read(self, &result);
                }
                // После ответа DocId «из сервера» — в следующий чек коррекции 1.05 сам не уйдёт.
                self.doc_id_from_response = true;
                success
            }
            Outcome::Failed(code, description) => self.fail(code, description),
            Outcome::Cancelled => self.fail(-3, "Запрос отменён"),
        }
    }

    fn transmit(&mut self, method: HttpMethod, path: &str, body: Option<String>) -> Outcome {
        if self.link.closed.load(Ordering::Acquire) {
            return Outcome::Failed(
                -1,
                "Коннектор закрыт. Создайте новый SkkmConnector.".to_string(),
            );
        }

        let (host, port) = parse_address(&self.Address);
        let url = format!("http://{host}:{port}/PrintService/api/v4/{path}");
        let (cancel_tx, cancel_rx) = oneshot::channel();
        *self.link.flight.lock().expect("слот отмены") = Some(cancel_tx);
        let _release = ReleaseFlight(Arc::clone(&self.link.flight));

        let client = match self.client() {
            Ok(client) => client.clone(),
            Err(message) => return Outcome::Failed(-1, message),
        };
        let token = self.Token.clone();
        let terminal_id = self.TerminalId.clone();
        self.runtime().block_on(async move {
            let mut request = client.request(method.into(), &url);
            request = request
                .header("api_key", &token)
                .header("terminalId", &terminal_id);
            if let Some(body) = body {
                request = request
                    .header("content-type", "application/json")
                    .body(body);
            } else if matches!(method, HttpMethod::Post) {
                // POST без тела: иначе сервер отвечает 411 (нет Content-Length).
                request = request
                    .header("content-length", "0")
                    .body(Vec::<u8>::new());
            }
            tokio::select! {
                biased;
                _ = cancel_rx => Outcome::Cancelled,
                result = request.send() => match result {
                    Ok(response) => read_response(response, &host, port).await,
                    Err(error) => Outcome::Failed(-1, format!("Ошибка соединения: {error}")),
                },
            }
        })
    }

    fn fail(&mut self, code: i32, description: impl Into<String>) -> bool {
        self.ErrorCode = code;
        self.ErrorDescription = description.into();
        false
    }

    fn client(&self) -> Result<&reqwest::Client, String> {
        if let Some(client) = self.link.http.get() {
            return Ok(client);
        }
        let client = reqwest::Client::builder()
            .build()
            .map_err(|error| format!("Ошибка соединения: {error}"))?;
        let _ = self.link.http.set(client);
        Ok(self.link.http.get().expect("клиент только что записан"))
    }

    fn runtime(&self) -> &tokio::runtime::Runtime {
        self.link.runtime.get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .enable_io()
                .enable_time()
                .build()
                .expect("среда для запроса к серверу")
        })
    }
}

enum Outcome {
    Done {
        success: bool,
        code: i32,
        description: String,
        result: Option<Value>,
    },
    Failed(i32, String),
    Cancelled,
}

impl From<HttpMethod> for reqwest::Method {
    fn from(method: HttpMethod) -> Self {
        match method {
            HttpMethod::Get => Self::GET,
            HttpMethod::Post => Self::POST,
        }
    }
}

async fn read_response(response: reqwest::Response, host: &str, port: u16) -> Outcome {
    let status = response.status().as_u16() as i32;
    let text = response.text().await.unwrap_or_default();
    if status != 200 {
        return Outcome::Failed(status, status_error(host, port, status, &text));
    }
    if text.trim().is_empty() {
        return Outcome::Done {
            success: false,
            code: 0,
            description: String::new(),
            result: None,
        };
    }
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(mut fields)) => Outcome::Done {
            success: fields
                .get("Success")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            code: json_code(fields.get("Code")),
            description: fields
                .get("Description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            result: fields.remove("Result"),
        },
        _ => Outcome::Failed(
            status,
            format!("{host}:{port} Код ошибки: {status}. Некорректный ответ сервера."),
        ),
    }
}

/// Разбирает `Address` на хост и порт (по умолчанию 4398).
fn parse_address(address: &str) -> (String, u16) {
    const DEFAULT_PORT: u16 = 4398;
    let value = address.trim();
    if value.is_empty() {
        return ("localhost".into(), DEFAULT_PORT);
    }
    let Some(separator) = value.rfind(':') else {
        return (value.to_string(), DEFAULT_PORT);
    };
    let Ok(port) = value[separator + 1..].parse::<u16>() else {
        return (value.to_string(), DEFAULT_PORT);
    };
    if port == 0 {
        return (value.to_string(), DEFAULT_PORT);
    }
    let host = if separator == 0 {
        "localhost".to_string()
    } else {
        value[..separator].to_string()
    };
    (host, port)
}

fn status_error(host: &str, port: u16, status: i32, body: &str) -> String {
    if let Some(description) = json_description(body).or_else(|| html_paragraph(body)) {
        return description;
    }
    let mut text = format!("{host}:{port} Код ошибки: {status}.");
    match status {
        401 => text.push_str(" Авторизация не пройдена."),
        404 => text.push_str(" Ресурс не найден на сервере."),
        500 => text.push_str(" Сбой на сервере."),
        _ => {}
    }
    text
}

fn json_code(value: Option<&Value>) -> i32 {
    match value {
        Some(Value::Number(number)) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|code| code.trunc() as i64))
            .and_then(|code| i32::try_from(code).ok())
            .unwrap_or(0),
        Some(Value::String(text)) => text.trim().parse().unwrap_or(0),
        _ => 0,
    }
}

fn json_description(body: &str) -> Option<String> {
    let trimmed = body.trim_start_matches(['\u{feff}', ' ', '\t', '\r', '\n']);
    if !trimmed.starts_with('{') {
        return None;
    }
    let value: Value = serde_json::from_str(trimmed).ok()?;
    let description = value.get("Description")?.as_str()?.trim();
    if description.is_empty() {
        None
    } else {
        Some(description.to_string())
    }
}

fn html_paragraph(body: &str) -> Option<String> {
    let lower = body.to_ascii_lowercase();
    let start = lower.find("<p>")? + 3;
    let end = start + lower[start..].find("</p>")?;
    let decoded = html_escape::decode_html_entities(&body[start..end]);
    let text = quoted(decoded.trim());
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
}

fn quoted(text: &str) -> &str {
    let Some(start) = text.find('"') else {
        return text;
    };
    let Some(end) = text[start + 1..].find('"') else {
        return text;
    };
    &text[start + 1..start + 1 + end]
}
