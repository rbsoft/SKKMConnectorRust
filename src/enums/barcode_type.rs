wire_enum! {
    /// Тип штрихкода. В JSON имя элемента (`QR`, `EAN13`), не число.
    #[allow(non_camel_case_types)]
    pub enum BarcodeType {
        QR = 0,
        EAN13 = 1,
        EAN8 = 2,
        CODE39 = 3,
        CODE93 = 4,
        CODE128 = 5,
        UPCA = 6,
        UPCE = 7,
        ITF = 8,
        CODABAR = 9,
        PDF417 = 10,
        CODE32 = 11,
    }
}

impl BarcodeType {
    /// Разбор тега в тексте строки (`[QR]`, `[ean13]`). Числовой тег не принимается.
    pub fn from_tag(tag: &str) -> Option<Self> {
        if tag.is_empty() || tag.as_bytes()[0].is_ascii_digit() {
            return None;
        }
        Self::ALL
            .into_iter()
            .find(|item| item.name().eq_ignore_ascii_case(tag))
    }

    const ALL: [Self; 12] = [
        Self::QR,
        Self::EAN13,
        Self::EAN8,
        Self::CODE39,
        Self::CODE93,
        Self::CODE128,
        Self::UPCA,
        Self::UPCE,
        Self::ITF,
        Self::CODABAR,
        Self::PDF417,
        Self::CODE32,
    ];
}
