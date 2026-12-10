wire_enum! {
    /// Выравнивание строки или штрихкода.
    /// В JSON текста и штрихкода уходит именем в нижнем регистре (`left`).
    pub enum PrintAlignment {
        Left = 0,
        Center = 1,
        Right = 2,
        Width = 3,
    }
}

impl PrintAlignment {
    /// Имя в JSON. Имена из ASCII, регистр не зависит от локали.
    pub const fn wire_name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
            Self::Width => "width",
        }
    }

    pub fn from_tag(tag: &str) -> Option<Self> {
        if tag.is_empty() || tag.as_bytes()[0].is_ascii_digit() {
            return None;
        }
        Self::ALL
            .into_iter()
            .find(|item| item.name().eq_ignore_ascii_case(tag))
    }

    const ALL: [Self; 4] = [Self::Left, Self::Center, Self::Right, Self::Width];
}
