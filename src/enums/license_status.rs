wire_enum! {
    /// Статус лицензии Сервера ККМ.
    pub enum LicenseStatus {
        /// Проверка ещё не проводилась.
        None = 0,
        Ok = 1,
        Fail = 2,
        Blocked = 3,
    }
}
