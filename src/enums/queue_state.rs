wire_enum! {
    /// Состояние очереди печати (`QueueState` в ответе очереди).
    pub enum QueueState {
        Stopped = 0,
        Running = 1,
        Paused = 2,
        StopPending = 3,
        ContinuePending = 4,
        QueueOverflow = 5,
    }
}
