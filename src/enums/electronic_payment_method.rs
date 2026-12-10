wire_enum! {
    /// Признак способа оплаты безналичными.
    /// 0 — предоплата 100%, это заданный способ, а не «поле пустое».
    pub enum ElectronicPaymentMethod {
        FullPrepayment = 0,
        PartialPrepayment = 1,
        Advance = 2,
        FullPayment = 3,
        PartialPaymentAndCredit = 4,
        CreditTransfer = 5,
        CreditPayment = 6,
    }
}
