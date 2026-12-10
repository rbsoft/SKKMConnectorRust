/// Ставка НДС. На провод уходит строкой, не порядковым номером.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TaxRate {
    /// Без НДС. Также подставляется для неизвестной строки.
    #[default]
    None,
    /// НДС 0%.
    Vat0,
    /// НДС 5%.
    Vat5,
    /// НДС 7%.
    Vat7,
    /// НДС 10%.
    Vat10,
    /// НДС 18%.
    Vat18,
    /// НДС 20%.
    Vat20,
    /// НДС 22%.
    Vat22,
    /// Расчётная ставка 5/105.
    Vat5_105,
    /// Расчётная ставка 7/107.
    Vat7_107,
    /// Расчётная ставка 10/110.
    Vat10_110,
    /// Расчётная ставка 18/118.
    Vat18_118,
    /// Расчётная ставка 20/120.
    Vat20_120,
    /// Расчётная ставка 22/122.
    Vat22_122,
}

impl TaxRate {
    /// Строка ставки для сервера ККМ.
    pub const fn as_wire(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Vat0 => "0",
            Self::Vat5 => "5",
            Self::Vat7 => "7",
            Self::Vat10 => "10",
            Self::Vat18 => "18",
            Self::Vat20 => "20",
            Self::Vat22 => "22",
            Self::Vat5_105 => "5/105",
            Self::Vat7_107 => "7/107",
            Self::Vat10_110 => "10/110",
            Self::Vat18_118 => "18/118",
            Self::Vat20_120 => "20/120",
            Self::Vat22_122 => "22/122",
        }
    }

    /// Разбор строки ставки. Неизвестная строка, в том числе пустая, — без НДС.
    pub fn from_wire(text: &str) -> Self {
        match text {
            "0" => Self::Vat0,
            "5" => Self::Vat5,
            "7" => Self::Vat7,
            "10" => Self::Vat10,
            "18" => Self::Vat18,
            "20" => Self::Vat20,
            "22" => Self::Vat22,
            "5/105" => Self::Vat5_105,
            "7/107" => Self::Vat7_107,
            "10/110" => Self::Vat10_110,
            "18/118" => Self::Vat18_118,
            "20/120" => Self::Vat20_120,
            "22/122" => Self::Vat22_122,
            _ => Self::None,
        }
    }
}
