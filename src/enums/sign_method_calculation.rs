wire_enum! {
    /// Признак способа расчёта (тег 1214).
    pub enum SignMethodCalculation {
        NotApplicable = 0,
        FullPrepayment = 1,
        PartialPrepayment = 2,
        Advance = 3,
        FullPayment = 4,
        PartialPaymentAndCredit = 5,
        CreditTransfer = 6,
        CreditPayment = 7,
    }
}
