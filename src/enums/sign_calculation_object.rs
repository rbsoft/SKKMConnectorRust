wire_enum! {
    /// Признак предмета расчёта (тег 1212).
    pub enum SignCalculationObject {
        NotApplicable = 0,
        Goods = 1,
        ExcisableGoods = 2,
        Work = 3,
        Service = 4,
        GamblingStake = 5,
        GamblingPrize = 6,
        LotteryTicket = 7,
        LotteryPrize = 8,
        IntellectualProperty = 9,
        Advance = 10,
        AgentFee = 11,
        Payout = 12,
        Other = 13,
        PropertyRight = 14,
        NonOperatingIncome = 15,
        OtherPayments = 16,
        TradeFee = 17,
        TouristTax = 18,
        Deposit = 19,
        Expense = 20,
        PensionContributionIp = 21,
        PensionContribution = 22,
        MedicalContributionIp = 23,
        MedicalContribution = 24,
        SocialContribution = 25,
        CasinoPayment = 26,
        CashWithdrawalByAgent = 27,
        /// Подакцизный товар с маркировкой без кода (АТНМ).
        ExcisableMarkedWithoutCode = 30,
        /// Подакцизный товар с маркировкой с кодом (АТМ).
        ExcisableMarkedWithCode = 31,
        /// Товар с маркировкой без кода, не подакцизный (ТНМ).
        MarkedWithoutCode = 32,
        /// Товар с маркировкой с кодом, не подакцизный (ТМ).
        MarkedWithCode = 33,
    }
}
