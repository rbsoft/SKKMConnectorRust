wire_enum! {
    /// Часовая зона места расчёта (тег 1011). 0 — из настроек ККТ.
    pub enum CheckTimeZone {
        Auto = 0,
        MskMinus1 = 1,
        Msk = 2,
        MskPlus1 = 3,
        MskPlus2 = 4,
        MskPlus3 = 5,
        MskPlus4 = 6,
        MskPlus5 = 7,
        MskPlus6 = 8,
        MskPlus7 = 9,
        MskPlus8 = 10,
        MskPlus9 = 11,
    }
}
