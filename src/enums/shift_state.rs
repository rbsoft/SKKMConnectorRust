wire_enum! {
    /// Состояние кассовой смены.
    pub enum ShiftState {
        Closed = 1,
        Opened = 2,
        /// Смена открыта больше 24 часов.
        Expired = 3,
    }
}
