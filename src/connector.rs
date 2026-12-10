//! Сессия коннектора. Поля сгруппированы так же, как блоки JSON чека.

use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;

use crate::{
    AgentType, BarcodeType, CheckTimeZone, CheckType, CorrectionTypes, Counter, DeviceClass,
    DeviceListResponse, ElectronicPayment, Fiscal, KktLicense, KmConfirmationType, LicenseStatus,
    LineStyle, LocalModuleStatus, MarkingPlannedStatus, MeasureOfQuantity, PictureAlignment,
    PositionTable, PrintAlignment, PrintFont, QueueTaskStatus, ShiftState, SignCalculationObject,
    SignMethodCalculation, TaxRate, TaxSystem, TextLine,
};
use crate::{CodeMarkInfo, ReportValue, Show};

/// Коннектор Сервера ККМ. Один экземпляр — одна сессия.
#[derive(Debug)]
#[allow(non_snake_case, clippy::struct_excessive_bools)]
pub struct SkkmConnector {
    /// Адрес сервера ККМ в виде хост:порт (например, `localhost:4398`).
    /// Порт можно опустить — тогда используется 4398.
    pub Address: String,
    /// Ключ доступа. Уходит заголовком `api_key`.
    pub Token: String,
    /// Идентификатор терминала. Уходит заголовком `terminalId`.
    pub TerminalId: String,
    /// Имя пула устройств.
    pub Pool: String,
    pub(crate) link: crate::session::Link,
    pub DeviceName: String,
    pub CashierName: String,
    pub CashierVatin: String,
    pub PaymentType: CheckType,
    pub TaxVariant: TaxSystem,
    pub CorrectionDataType: Show<CorrectionTypes>,
    pub CorrectionDataDescription: String,
    pub CorrectionDataDate: Show<NaiveDateTime>,
    pub CorrectionDataNumber: String,
    pub CustomerInfo: String,
    pub CustomerVatin: String,
    pub CustomerEmail: String,
    pub CustomerPhone: String,
    pub CustomerDateOfBirth: String,
    pub CustomerCitizenship: String,
    pub CustomerDocumentTypeCode: String,
    pub CustomerDocumentData: String,
    pub CustomerAddress: String,
    pub SaleLocation: String,
    pub SaleAddress: String,
    pub SenderEmail: String,
    pub IsOperationOnline: bool,
    pub IndustryAttributeIdentifierFoiv: String,
    pub IndustryAttributeDocumentDate: String,
    pub IndustryAttributeDocumentNumber: String,
    pub IndustryAttributeAttributeValue: String,
    pub UserAttributeName: String,
    pub UserAttributeValue: String,
    pub OperationalAttributeDateTime: String,
    pub OperationalAttributeOperationID: Option<i32>,
    pub OperationalAttributeOperationData: String,
    pub electronic_payments: Vec<ElectronicPayment>,
    pub IsElectronically: bool,
    pub TimeZone: Show<CheckTimeZone>,
    pub TextBefore: String,
    pub TextAfter: String,
    pub AdditionalAttribute: String,
    pub AgentSign: Show<AgentType>,
    pub PayingAgentOperation: String,
    pub PayingAgentPhone: Vec<String>,
    pub ReceivePaymentsOperatorPhone: Vec<String>,
    pub MoneyTransferOperatorPhone: Vec<String>,
    pub MoneyTransferOperatorName: String,
    pub MoneyTransferOperatorAddress: String,
    pub MoneyTransferOperatorVatin: String,
    pub VendorDataName: String,
    pub VendorDataPhones: Vec<String>,
    pub VendorDataVatin: String,
    pub Cash: f64,
    pub ElectronicPayment: f64,
    pub AdvancePayment: f64,
    pub Credit: f64,
    pub CashProvision: f64,
    pub positions: PositionTable,
    pub SumTaxNone: Option<f64>,
    pub SumTax0: Option<f64>,
    pub SumTax5: Option<f64>,
    pub SumTax7: Option<f64>,
    pub SumTax10: Option<f64>,
    pub SumTax18: Option<f64>,
    pub SumTax20: Option<f64>,
    pub SumTax22: Option<f64>,
    pub SumTax105: Option<f64>,
    pub SumTax107: Option<f64>,
    pub SumTax110: Option<f64>,
    pub SumTax118: Option<f64>,
    pub SumTax120: Option<f64>,
    pub SumTax122: Option<f64>,
    pub CashAmount: f64,
    /// Текст нефискального документа.
    pub Text: String,
    pub MarkingCode: String,
    pub PlannedStatus: MarkingPlannedStatus,
    pub Quantity: f64,
    pub MeasureOfQuantity: MeasureOfQuantity,
    pub FractionalQuantityNumerator: i32,
    pub FractionalQuantityDenominator: i32,
    pub NotSendToServer: bool,
    pub WaitForResult: bool,
    pub Guid: String,
    pub ConfirmationType: KmConfirmationType,
    pub Codes: String,
    pub ErrorCode: i32,
    pub ErrorDescription: String,
    /// Таблица последнего ответа: поле `Result`, развёрнутое в строки.
    pub ReportValues: Vec<ReportValue>,
    /// Код маркировки из результата проверки в ОИСМ.
    pub CodeMarkInfo: Option<CodeMarkInfo>,
    /// Коды из проверки через сервис, ТС ПИоТ или локальный модуль.
    pub MarkingCodes: Vec<CodeMarkInfo>,
    pub Counter: Vec<Counter>,
    pub DeviceList: Vec<DeviceListResponse>,
    pub KktLicenses: Vec<KktLicense>,
    pub FiscalSign: String,
    pub FiscalDatetime: Show<NaiveDateTime>,
    pub ShiftNumber: i32,
    pub ShiftState: Show<ShiftState>,
    pub CheckNumber: i32,
    pub LastCheckNumber: i32,
    pub CheckNumberInShift: i32,
    pub NumberOfChecks: i32,
    pub NumberOfDocuments: i32,
    pub DocumentsCounter: i32,
    pub ShiftClosingCheckNumber: i32,
    pub CashBalance: Decimal,
    pub NonZeroSum: Decimal,
    pub ShiftIncomeSum: Decimal,
    pub ShiftIncomeCount: i32,
    pub ShiftOutcomeSum: Decimal,
    pub ShiftOutcomeCount: i32,
    pub DrawerNumber: i32,
    pub FnFFDVersion: String,
    pub TaskType: Show<CheckType>,
    pub PoolId: String,
    pub ResultCode: i32,
    pub ResultDescription: String,
    pub SentToPrint: Show<QueueTaskStatus>,
    pub NumberInQueue: i32,
    pub QueueSize: i32,
    pub DateTime: Show<NaiveDateTime>,
    pub FnSerialNumber: String,
    pub RnNumber: String,
    pub FnFnsUrl: String,
    pub FnValidityDate: String,
    pub ResourcesFn: i32,
    pub OrganizationInfo: String,
    pub FnVatin: String,
    pub FnOfdName: String,
    pub FnOfdVatin: String,
    pub FnSaleAddress: String,
    pub FnSaleLocation: String,
    pub FnWarningsIsCriticalError: bool,
    pub FnWarningsIsMemoryOverflow: bool,
    pub FnWarningsIsNeedReplacement: bool,
    pub FnWarningsIsOfdTimeout: bool,
    pub FnWarningsIsResourceExhausted: bool,
    pub BacklogDocumentsCounter: i64,
    pub BacklogDocumentFirstNumber: i64,
    pub BacklogDocumentFirstDateTime: Show<NaiveDateTime>,
    pub IsFnPresent: bool,
    pub IsFnError: bool,
    pub IsIsmDisconnected: bool,
    pub IsOfdDisconnected: bool,
    pub IsShiftOpened: bool,
    pub IsShiftExpired: bool,
    pub IsDrawerOpened: bool,
    pub IsCheckPaperPresent: bool,
    pub IsControlPaperPresent: bool,
    pub TotalSum: Decimal,
    pub OpenShiftDate: Show<NaiveDateTime>,
    pub ServerTime: Show<NaiveDateTime>,
    pub DeviceTime: Show<NaiveDateTime>,
    pub ErrorCodeDescription: String,
    pub LicenseStatus: Show<LicenseStatus>,
    pub DeviceModel: String,
    pub DeviceSerialNumber: String,
    pub DeviceFirmwareVersion: String,
    pub DeviceConfigurationVersion: String,
    pub DeviceFfdVersion: String,
    pub DeviceFnFfdVersion: String,
    pub DeviceClass: Show<DeviceClass>,
    pub DeviceTimeZone: Show<CheckTimeZone>,
    pub DeviceIsFiscal: bool,
    pub DeviceLineLength: i32,
    pub DeviceLineLengthPixels: i32,
    pub DriverType: String,
    pub DriverVersion: String,
    pub DriverVendor: String,
    pub ServerVersion: String,
    pub Product: String,
    pub IsmConnected: bool,
    pub FormatChecking: bool,
    pub Checking: bool,
    pub CheckingResult: bool,
    pub KmResult: bool,
    pub StatusInfo: Show<i32>,
    pub HandleCode: i32,
    pub RequestStatus: i32,
    pub MarkingAnswerCode: i32,
    pub MarkingDescription: String,
    pub ReqId: String,
    pub ReqTimestamp: i64,
    pub MarkingModuleStatus: Show<LocalModuleStatus>,
    pub RequiresDownload: bool,
    pub MarkingLastUpdate: i64,
    pub MarkingLastSync: i64,
    pub IsCheckedOffline: bool,
    pub MarkingModuleVersion: String,
    pub MarkingModuleId: String,
    pub MarkingServiceUrl: String,
    /// Идентификатор документа. В коррекцию 1.05 входит только явно заданный, не оставшийся от ответа.
    pub DocId: String,
    /// true — DocId из ответа сервера; сбрасывается в Clear/NewCheck и при новой сессии.
    pub(crate) doc_id_from_response: bool,
    pub(crate) call_succeeded: bool,
    /// Фильтр списков документов. Пусто — параметр в запрос не входит.
    pub FromDate: Option<NaiveDate>,
    pub ToDate: Option<NaiveDate>,
    /// Фильтр списков: обработан документ или нет. `None` — параметр не уходит.
    pub IsProcessed: Show<bool>,
}

impl SkkmConnector {
    /// Новая сессия. Сервер — `localhost:4398`, остальные поля пустые.
    pub fn new() -> Self {
        Self {
            Address: "localhost:4398".to_string(),
            Token: String::new(),
            TerminalId: String::new(),
            Pool: String::new(),
            link: crate::session::Link::new(),
            DeviceName: String::new(),
            CashierName: String::new(),
            CashierVatin: String::new(),
            PaymentType: CheckType::Sale,
            TaxVariant: TaxSystem::Osn,
            CorrectionDataType: Show(None),
            CorrectionDataDescription: String::new(),
            CorrectionDataDate: Show(None),
            CorrectionDataNumber: String::new(),
            CustomerInfo: String::new(),
            CustomerVatin: String::new(),
            CustomerEmail: String::new(),
            CustomerPhone: String::new(),
            CustomerDateOfBirth: String::new(),
            CustomerCitizenship: String::new(),
            CustomerDocumentTypeCode: String::new(),
            CustomerDocumentData: String::new(),
            CustomerAddress: String::new(),
            SaleLocation: String::new(),
            SaleAddress: String::new(),
            SenderEmail: String::new(),
            IsOperationOnline: false,
            IndustryAttributeIdentifierFoiv: String::new(),
            IndustryAttributeDocumentDate: String::new(),
            IndustryAttributeDocumentNumber: String::new(),
            IndustryAttributeAttributeValue: String::new(),
            UserAttributeName: String::new(),
            UserAttributeValue: String::new(),
            OperationalAttributeDateTime: String::new(),
            OperationalAttributeOperationID: None,
            OperationalAttributeOperationData: String::new(),
            electronic_payments: Vec::new(),
            IsElectronically: false,
            TimeZone: Show(None),
            TextBefore: String::new(),
            TextAfter: String::new(),
            AdditionalAttribute: String::new(),
            AgentSign: Show(None),
            PayingAgentOperation: String::new(),
            PayingAgentPhone: Vec::new(),
            ReceivePaymentsOperatorPhone: Vec::new(),
            MoneyTransferOperatorPhone: Vec::new(),
            MoneyTransferOperatorName: String::new(),
            MoneyTransferOperatorAddress: String::new(),
            MoneyTransferOperatorVatin: String::new(),
            VendorDataName: String::new(),
            VendorDataPhones: Vec::new(),
            VendorDataVatin: String::new(),
            Cash: 0.0,
            ElectronicPayment: 0.0,
            AdvancePayment: 0.0,
            Credit: 0.0,
            CashProvision: 0.0,
            positions: PositionTable::default(),
            SumTaxNone: None,
            SumTax0: None,
            SumTax5: None,
            SumTax7: None,
            SumTax10: None,
            SumTax18: None,
            SumTax20: None,
            SumTax22: None,
            SumTax105: None,
            SumTax107: None,
            SumTax110: None,
            SumTax118: None,
            SumTax120: None,
            SumTax122: None,
            CashAmount: 0.0,
            Text: String::new(),
            MarkingCode: String::new(),
            PlannedStatus: MarkingPlannedStatus::Sold,
            Quantity: 1.0,
            MeasureOfQuantity: MeasureOfQuantity::Piece,
            FractionalQuantityNumerator: 0,
            FractionalQuantityDenominator: 0,
            NotSendToServer: false,
            WaitForResult: false,
            Guid: String::new(),
            ConfirmationType: KmConfirmationType::Included,
            Codes: String::new(),
            ErrorCode: 0,
            ErrorDescription: String::new(),
            ReportValues: Vec::new(),
            CodeMarkInfo: None,
            MarkingCodes: Vec::new(),
            Counter: Vec::new(),
            DeviceList: Vec::new(),
            KktLicenses: Vec::new(),
            FiscalSign: String::new(),
            FiscalDatetime: Show(None),
            ShiftNumber: 0,
            ShiftState: Show(None),
            CheckNumber: 0,
            LastCheckNumber: 0,
            CheckNumberInShift: 0,
            NumberOfChecks: 0,
            NumberOfDocuments: 0,
            DocumentsCounter: 0,
            ShiftClosingCheckNumber: 0,
            CashBalance: Decimal::ZERO,
            NonZeroSum: Decimal::ZERO,
            ShiftIncomeSum: Decimal::ZERO,
            ShiftIncomeCount: 0,
            ShiftOutcomeSum: Decimal::ZERO,
            ShiftOutcomeCount: 0,
            DrawerNumber: 0,
            FnFFDVersion: String::new(),
            TaskType: Show(None),
            PoolId: String::new(),
            ResultCode: 0,
            ResultDescription: String::new(),
            SentToPrint: Show(None),
            NumberInQueue: 0,
            QueueSize: 0,
            DateTime: Show(None),
            FnSerialNumber: String::new(),
            RnNumber: String::new(),
            FnFnsUrl: String::new(),
            FnValidityDate: String::new(),
            ResourcesFn: 0,
            OrganizationInfo: String::new(),
            FnVatin: String::new(),
            FnOfdName: String::new(),
            FnOfdVatin: String::new(),
            FnSaleAddress: String::new(),
            FnSaleLocation: String::new(),
            FnWarningsIsCriticalError: false,
            FnWarningsIsMemoryOverflow: false,
            FnWarningsIsNeedReplacement: false,
            FnWarningsIsOfdTimeout: false,
            FnWarningsIsResourceExhausted: false,
            BacklogDocumentsCounter: 0,
            BacklogDocumentFirstNumber: 0,
            BacklogDocumentFirstDateTime: Show(None),
            IsFnPresent: false,
            IsFnError: false,
            IsIsmDisconnected: false,
            IsOfdDisconnected: false,
            IsShiftOpened: false,
            IsShiftExpired: false,
            IsDrawerOpened: false,
            IsCheckPaperPresent: false,
            IsControlPaperPresent: false,
            TotalSum: Decimal::ZERO,
            OpenShiftDate: Show(None),
            ServerTime: Show(None),
            DeviceTime: Show(None),
            ErrorCodeDescription: String::new(),
            LicenseStatus: Show(None),
            DeviceModel: String::new(),
            DeviceSerialNumber: String::new(),
            DeviceFirmwareVersion: String::new(),
            DeviceConfigurationVersion: String::new(),
            DeviceFfdVersion: String::new(),
            DeviceFnFfdVersion: String::new(),
            DeviceClass: Show(None),
            DeviceTimeZone: Show(None),
            DeviceIsFiscal: false,
            DeviceLineLength: 0,
            DeviceLineLengthPixels: 0,
            DriverType: String::new(),
            DriverVersion: String::new(),
            DriverVendor: String::new(),
            ServerVersion: String::new(),
            Product: String::new(),
            IsmConnected: false,
            FormatChecking: false,
            Checking: false,
            CheckingResult: false,
            KmResult: false,
            StatusInfo: Show(None),
            HandleCode: 0,
            RequestStatus: 0,
            MarkingAnswerCode: 0,
            MarkingDescription: String::new(),
            ReqId: String::new(),
            ReqTimestamp: 0,
            MarkingModuleStatus: Show(None),
            RequiresDownload: false,
            MarkingLastUpdate: 0,
            MarkingLastSync: 0,
            IsCheckedOffline: false,
            MarkingModuleVersion: String::new(),
            MarkingModuleId: String::new(),
            MarkingServiceUrl: String::new(),
            DocId: String::new(),
            doc_id_from_response: false,
            call_succeeded: false,
            FromDate: None,
            ToDate: None,
            IsProcessed: Show(None),
        }
    }
}

impl SkkmConnector {
    /// Сброс полей ответа перед разбором. Строки пустые, списки пустые, числа — ноль.
    /// Адрес, ключ, касса, кассир и тело чека остаются.
    pub(crate) fn reset_output(&mut self) {
        self.ErrorCode = 0;
        self.ErrorDescription.clear();
        self.call_succeeded = false;
        self.ReportValues.clear();
        self.CodeMarkInfo = None;
        self.MarkingCodes.clear();
        self.Counter.clear();
        self.DeviceList.clear();
        self.KktLicenses.clear();
        self.DocId.clear();
        self.FiscalSign.clear();
        self.FiscalDatetime = Show(None);
        self.ShiftNumber = 0;
        self.ShiftState = Show(None);
        self.CheckNumber = 0;
        self.LastCheckNumber = 0;
        self.CheckNumberInShift = 0;
        self.NumberOfChecks = 0;
        self.NumberOfDocuments = 0;
        self.DocumentsCounter = 0;
        self.ShiftClosingCheckNumber = 0;
        self.CashBalance = Decimal::ZERO;
        self.NonZeroSum = Decimal::ZERO;
        self.ShiftIncomeSum = Decimal::ZERO;
        self.ShiftIncomeCount = 0;
        self.ShiftOutcomeSum = Decimal::ZERO;
        self.ShiftOutcomeCount = 0;
        self.DrawerNumber = 0;
        self.CashAmount = 0.0;
        self.IsProcessed = Show(None);
        self.FnFFDVersion.clear();
        self.TaskType = Show(None);
        self.PoolId.clear();
        self.ResultCode = 0;
        self.ResultDescription.clear();
        self.SentToPrint = Show(None);
        self.NumberInQueue = 0;
        self.QueueSize = 0;
        self.DateTime = Show(None);
        self.FnSerialNumber.clear();
        self.RnNumber.clear();
        self.FnFnsUrl.clear();
        self.FnValidityDate.clear();
        self.ResourcesFn = 0;
        self.OrganizationInfo.clear();
        self.FnVatin.clear();
        self.FnOfdName.clear();
        self.FnOfdVatin.clear();
        self.FnSaleAddress.clear();
        self.FnSaleLocation.clear();
        self.FnWarningsIsCriticalError = false;
        self.FnWarningsIsMemoryOverflow = false;
        self.FnWarningsIsNeedReplacement = false;
        self.FnWarningsIsOfdTimeout = false;
        self.FnWarningsIsResourceExhausted = false;
        self.BacklogDocumentsCounter = 0;
        self.BacklogDocumentFirstNumber = 0;
        self.BacklogDocumentFirstDateTime = Show(None);
        self.IsFnPresent = false;
        self.IsFnError = false;
        self.IsIsmDisconnected = false;
        self.IsOfdDisconnected = false;
        self.IsShiftOpened = false;
        self.IsShiftExpired = false;
        self.IsDrawerOpened = false;
        self.IsCheckPaperPresent = false;
        self.IsControlPaperPresent = false;
        self.TotalSum = Decimal::ZERO;
        self.OpenShiftDate = Show(None);
        self.ServerTime = Show(None);
        self.DeviceTime = Show(None);
        self.ErrorCodeDescription.clear();
        self.LicenseStatus = Show(None);
        self.DeviceModel.clear();
        self.DeviceSerialNumber.clear();
        self.DeviceFirmwareVersion.clear();
        self.DeviceConfigurationVersion.clear();
        self.DeviceFfdVersion.clear();
        self.DeviceFnFfdVersion.clear();
        self.DeviceClass = Show(None);
        self.DeviceTimeZone = Show(None);
        self.DeviceIsFiscal = false;
        self.DeviceLineLength = 0;
        self.DeviceLineLengthPixels = 0;
        self.DriverType.clear();
        self.DriverVersion.clear();
        self.DriverVendor.clear();
        self.ServerVersion.clear();
        self.Product.clear();
        self.IsmConnected = false;
        self.FormatChecking = false;
        self.Checking = false;
        self.CheckingResult = false;
        self.KmResult = false;
        self.StatusInfo = Show(None);
        self.HandleCode = 0;
        self.RequestStatus = 0;
        self.MarkingAnswerCode = 0;
        self.MarkingDescription.clear();
        self.ReqId.clear();
        self.ReqTimestamp = 0;
        self.MarkingModuleStatus = Show(None);
        self.RequiresDownload = false;
        self.MarkingLastUpdate = 0;
        self.MarkingLastSync = 0;
        self.IsCheckedOffline = false;
        self.MarkingModuleVersion.clear();
        self.MarkingModuleId.clear();
        self.MarkingServiceUrl.clear();
    }

    #[allow(non_snake_case)]
    pub fn AddElectronicPaymentInfo(
        &mut self,
        amount: impl crate::IntoAmount,
        method: impl Into<Option<crate::ElectronicPaymentMethod>>,
        identifiers: impl Into<String>,
        information: impl Into<String>,
    ) {
        self.electronic_payments.push(ElectronicPayment {
            Amount: amount.to_f64(),
            PaymentMethod: method.into(),
            Identifiers: identifiers.into(),
            AdditionalInformation: information.into(),
        });
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "same arguments as SkkmConnector.AddPosition"
    )]
    #[allow(non_snake_case)]
    pub fn AddPosition(
        &mut self,
        name: impl Into<String>,
        quantity: impl crate::IntoAmount,
        price: impl crate::IntoAmount,
        sum: impl crate::IntoAmount,
        tax: TaxRate,
        sign_calculation_object: SignCalculationObject,
        sign_method_calculation: SignMethodCalculation,
        measure_of_quantity: impl Into<Option<crate::MeasureOfQuantity>>,
    ) -> &mut Fiscal {
        self.positions.add_fiscal(Fiscal {
            name: name.into(),
            quantity: quantity.to_f64(),
            price_with_discount: price.to_f64(),
            sum_with_discount: sum.to_f64(),
            tax,
            sign_calculation_object: Some(sign_calculation_object),
            sign_method_calculation: Some(sign_method_calculation),
            measure_of_quantity: measure_of_quantity.into(),
            ..Fiscal::default()
        })
    }

    /// Текст со шрифтом Normal и выравниванием влево.
    #[allow(non_snake_case)]
    pub fn AddText(&mut self, text: impl Into<String>) -> &mut TextLine {
        self.AddTextStyled(text, PrintFont::Normal, PrintAlignment::Left)
    }

    #[allow(non_snake_case)]
    pub fn AddTextStyled(
        &mut self,
        text: impl Into<String>,
        font: PrintFont,
        alignment: PrintAlignment,
    ) -> &mut TextLine {
        self.positions.add_text(TextLine {
            text: text.into(),
            font: Some(font),
            alignment: Some(alignment),
        })
    }

    /// Картинка. Выравнивание по центру, как в C# `AddPicture` по умолчанию.
    #[allow(non_snake_case)]
    pub fn AddPicture(&mut self, value: impl Into<String>) {
        self.positions
            .add_picture(value.into(), PictureAlignment::Center);
    }

    /// Разделительная линия. В C# по умолчанию `Solid`; в Rust стиль передаётся явно.
    #[allow(non_snake_case)]
    pub fn AddSeparatorLine(&mut self, line_style: LineStyle) {
        self.positions.add_separator(line_style);
    }

    /// Штрихкод. Выравнивание по центру, как в C# `AddBarcode` по умолчанию.
    #[allow(non_snake_case)]
    pub fn AddBarcode(&mut self, barcode_type: BarcodeType, value: impl Into<String>) {
        self.positions
            .add_barcode(barcode_type, value.into(), PrintAlignment::Center);
    }

    /// Очищает данные чека. Тип чека, СНО, кассира и маркировку не сбрасывает.
    #[allow(non_snake_case)]
    pub fn Clear(&mut self) {
        self.CustomerInfo.clear();
        self.CustomerVatin.clear();
        self.CustomerEmail.clear();
        self.CustomerPhone.clear();
        self.CustomerDateOfBirth.clear();
        self.CustomerCitizenship.clear();
        self.CustomerDocumentTypeCode.clear();
        self.CustomerDocumentData.clear();
        self.CustomerAddress.clear();
        self.SenderEmail.clear();
        self.SaleAddress.clear();
        self.SaleLocation.clear();
        self.TimeZone = Show(None);
        self.UserAttributeName.clear();
        self.UserAttributeValue.clear();
        self.TextBefore.clear();
        self.TextAfter.clear();
        self.positions.clear();
        self.electronic_payments.clear();
        self.Cash = 0.0;
        self.ElectronicPayment = 0.0;
        self.AdvancePayment = 0.0;
        self.Credit = 0.0;
        self.CashProvision = 0.0;
        self.CashAmount = 0.0;
        self.CorrectionDataType = Show(None);
        self.CorrectionDataDescription.clear();
        self.CorrectionDataDate = Show(None);
        self.CorrectionDataNumber.clear();
        self.AdditionalAttribute.clear();
        self.IsElectronically = false;
        self.IsOperationOnline = false;
        self.AgentSign = Show(None);
        self.PayingAgentOperation.clear();
        self.PayingAgentPhone.clear();
        self.ReceivePaymentsOperatorPhone.clear();
        self.MoneyTransferOperatorPhone.clear();
        self.MoneyTransferOperatorName.clear();
        self.MoneyTransferOperatorAddress.clear();
        self.MoneyTransferOperatorVatin.clear();
        self.VendorDataName.clear();
        self.VendorDataPhones.clear();
        self.VendorDataVatin.clear();
        self.OperationalAttributeDateTime.clear();
        self.OperationalAttributeOperationID = None;
        self.OperationalAttributeOperationData.clear();
        self.IndustryAttributeIdentifierFoiv.clear();
        self.IndustryAttributeDocumentDate.clear();
        self.IndustryAttributeDocumentNumber.clear();
        self.IndustryAttributeAttributeValue.clear();
        self.Counter.clear();
        self.FiscalDatetime = Show(None);
        self.ShiftNumber = 0;
        self.CheckNumber = 0;
        self.ErrorCode = 0;
        self.ErrorDescription.clear();
        self.SumTaxNone = None;
        self.SumTax0 = None;
        self.SumTax5 = None;
        self.SumTax7 = None;
        self.SumTax10 = None;
        self.SumTax18 = None;
        self.SumTax20 = None;
        self.SumTax22 = None;
        self.SumTax105 = None;
        self.SumTax107 = None;
        self.SumTax110 = None;
        self.SumTax118 = None;
        self.SumTax120 = None;
        self.SumTax122 = None;
        self.FromDate = None;
        self.ToDate = None;
        self.IsProcessed = Show(None);
        self.DocId.clear();
        self.doc_id_from_response = false;
    }

    /// Очищает предыдущий чек и задаёт тип операции и СНО. Кассир остаётся в полях.
    #[allow(non_snake_case)]
    pub fn NewCheck(&mut self, payment_type: CheckType, tax_variant: TaxSystem) {
        self.Clear();
        self.PaymentType = payment_type;
        self.TaxVariant = tax_variant;
    }
}
