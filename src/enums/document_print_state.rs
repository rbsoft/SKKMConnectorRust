wire_enum! {
    /// Состояние печати документа (`DocState` в ответе очереди / задания).
    pub enum DocumentPrintState {
        NotFound = -1,
        BeginPrinting = 0,
        Printed = 1,
        PrintingError = 2,
        PrintingRepeat = 3,
        AddedToQueue = 4,
        RemovedFromQueue = 5,
        NotAddedToQueue = 6,
        IncorrectTaskType = 7,
        UnknownTaskType = 8,
        PoolDeviceAssigned = 9,
        PoolDeviceErased = 10,
        Printing = 11,
        BeginOpenCheck = 12,
        BeginCloseCheck = 13,
        CantPrinting = 14,
        CantReanimation = 15,
        ReanimationSuccessed = 16,
        PaperNotFound = 17,
        PrintingWithCorrection = 18,
    }
}
