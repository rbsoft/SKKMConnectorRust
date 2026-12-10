wire_enum! {
    /// Тип драйвера устройства.
    pub enum DeviceType {
        Shtrih = 1,
        /// 1С 4.7.
        Native1C = 2,
        AtolFRv10 = 3,
        RrElectro = 4,
        /// 1С 5.0.
        Native1C5000 = 5,
        KktLab = 6,
        TorgBalance = 7,
        EmulatorFR = 100,
    }
}
