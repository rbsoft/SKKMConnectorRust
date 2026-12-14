# SKKM Connector Rust

Библиотека `skkm-connector` — обёртка над REST API для приложений на Rust.

## Возможности

- **Полное покрытие REST API Сервера ККМ 4.0**.
- **Объектный доступ к функциям Сервера ККМ** — программисту нет необходимости выполнять запросы к REST API, требуется создать объект `SkkmConnector` и вызывать его методы.

Полный список методов и какие свойства они изменяют — в [Методы](Методы.md). Примеры их использования и вывода — в [Примеры использования.md](Примеры%20использования.md).

## Требования

- Rust (edition 2024)
- Сервер ККМ 4.0 (порт по умолчанию `4398`)
- `Token` — только если на сервере выключен анонимный доступ

## Использование

Один экземпляр `SkkmConnector` — одна рабочая сессия.

1. Задайте подключение: адрес, токен, имя кассы, кассира.
2. Перед новым чеком вызовите `NewCheck` — очистятся позиции, оплаты, покупатель и коррекция. Кассир, `PaymentType` и `TaxVariant` не сбрасываются.
3. Заполните свойства под операцию. Дату коррекции задают `date` и `datetime`: `date(2026, 10, 11)` — дата без времени, `datetime(2026, 10, 11, 15, 30, 0)` — дата и время.
4. Вызовите метод.
5. При ошибке читайте `ErrorCode` и `ErrorDescription`.

```rust
use skkm_connector::*;

if !connector.PrintCheck() {
    panic!("{}: {}", connector.ErrorCode, connector.ErrorDescription);
}
```

Ограничения:

- коннектор не проверяет состав чека;
- после `close()` экземпляр использовать нельзя.

### Параметры подключения

| Свойство     | Тип    | Обязательный | По умолчанию     | Назначение                                                                                                     |
| ------------ | ------ | ------------ | ---------------- | -------------------------------------------------------------------------------------------------------------- |
| Address      | String | +            | localhost:4398   | Адрес сервера ККМ (`хост` или `хост:порт`). Порт можно опустить — тогда 4398.                                  |
| Token        | String | -            |                  | Токен авторизации (`api_key`). <br>Если включен анонимный доступ к REST API, то указывать токен необязательно. |
| DeviceName   | String | +            |                  | Имя устройства на сервере                                                                                      |
| CashierName  | String | -            |                  | ФИО кассира                                                                                                    |
| CashierVatin | String | -            |                  | ИНН кассира                                                                                                    |
| TerminalId   | String | -            |                  | Идентификатор рабочего места (`terminalId`)                                                                    |

### Примеры

#### Получение подробной информации о ККТ

```rust
use skkm_connector::*;

let mut connector = SkkmConnector::new();
connector.Address = String::from("localhost");
connector.DeviceName = String::from("Emulator");
connector.Token = String::from("a6261fa7-6675-41c6-a9f5-cee920e1d71c");

if connector.GetKktInfo() {
    println!("ФФД: {}, строка: {}", connector.DeviceFfdVersion, connector.DeviceLineLength);
} else {
    println!("{}: {}", connector.ErrorCode, connector.ErrorDescription);
}
```

#### Открытие смены

```rust
use skkm_connector::*;

let mut connector = SkkmConnector::new();
connector.Address = String::from("localhost");
connector.DeviceName = String::from("Emulator");
connector.CashierName = String::from("Иванов И.В.");
connector.CashierVatin = String::from("520205004556");

if connector.OpenShift() {
    println!("Смена открыта: {}", connector.ShiftNumber);
} else {
    println!("{}: {}", connector.ErrorCode, connector.ErrorDescription);
}
```

#### Чек прихода

```rust
use skkm_connector::*;

let mut connector = SkkmConnector::new();
connector.Address = String::from("localhost");
connector.DeviceName = String::from("Emulator");
connector.CashierName = String::from("Иванов И.В.");

connector.NewCheck(CheckType::Sale, TaxSystem::Osn);

connector.AddPosition(
    "Кофе",
    2,
    50,
    100,
    TaxRate::Vat22,
    SignCalculationObject::Goods,
    SignMethodCalculation::FullPayment,
    MeasureOfQuantity::Piece,
);

connector.Cash = 100.0;

if connector.PrintCheck() {
    println!(
        "ФП: {}, смена: {}, DocId: {}",
        connector.FiscalSign, connector.ShiftNumber, connector.DocId
    );
} else {
    println!("{}: {}", connector.ErrorCode, connector.ErrorDescription);
}
```

## Установка

Имя пакета в Cargo: `skkm-connector`. В коде: `use skkm_connector::*;`.

### Подключить к своему проекту

Обычный способ в Rust — зависимость от этого репозитория (каталог с `Cargo.toml` и `src/`):

```toml
[dependencies]
skkm-connector = { path = "../skkm-connector" }
```

Путь — относительно `Cargo.toml` вашего приложения. Затем:

```powershell
cargo build
```

### Сборка архива пакета (Cargo)

Проверка и упаковка в `.crate` :

```powershell
cargo package
```

Архив появится в `target/package/skkm-connector-<version>.crate`.
