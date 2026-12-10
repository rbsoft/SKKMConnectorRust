wire_enum! {
    /// Признак агента (тег 1222).
    pub enum AgentType {
        BankPaymentAgent = 0,
        BankPaymentSubagent = 1,
        PaymentAgent = 2,
        PaymentSubagent = 3,
        Attorney = 4,
        Commissioner = 5,
        Agent = 6,
    }
}
