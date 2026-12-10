wire_enum! {
    /// Статус задания в очереди печати. Ошибка — код −1.
    pub enum QueueTaskStatus {
        New = 0,
        Sent = 1,
        Ok = 2,
        Error = -1,
    }
}
