wire_enum! {
    /// Планируемый статус товара при проверке кода маркировки (таблица 105).
    pub enum MarkingPlannedStatus {
        NotSpecified = 0,
        Sold = 1,
        InSale = 2,
        Returned = 3,
        PartiallyReturned = 4,
        PieceInSale = 5,
        MeasuredSold = 6,
        Unchanged = 255,
    }
}
