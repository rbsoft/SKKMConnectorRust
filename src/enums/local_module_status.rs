wire_enum! {
    /// Статус локального модуля «Честный знак».
    pub enum LocalModuleStatus {
        Unknown = 0,
        Ready = 1,
        Initialization = 2,
        Failure = 3,
        NotConfigured = 4,
    }
}
