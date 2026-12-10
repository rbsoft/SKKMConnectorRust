wire_enum! {
    /// Мера количества предмета расчёта (таблица 114 ФФД).
    pub enum MeasureOfQuantity {
        Piece = 0,
        Gram = 10,
        Kilogram = 11,
        Tonne = 12,
        Centimeter = 20,
        Decimeter = 21,
        Meter = 22,
        SquareCentimeter = 30,
        SquareDecimeter = 31,
        SquareMeter = 32,
        Milliliter = 40,
        Liter = 41,
        CubicMeter = 42,
        KilowattHour = 50,
        Gigacalorie = 51,
        Day = 70,
        Hour = 71,
        Minute = 72,
        Second = 73,
        Kilobyte = 80,
        Megabyte = 81,
        Gigabyte = 82,
        Terabyte = 83,
        Other = 255,
    }
}
