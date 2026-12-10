wire_enum! {
    /// Шрифт текстовой строки. В JSON имя элемента (`Normal`, `H1`).
    pub enum PrintFont {
        Normal = 0,
        Bold = 1,
        Small = 2,
        Medium = 3,
        Big = 4,
        H1 = 5,
        H2 = 6,
        H3 = 7,
        H4 = 8,
        H5 = 9,
    }
}

impl PrintFont {
    pub fn from_tag(tag: &str) -> Option<Self> {
        if tag.is_empty() || tag.as_bytes()[0].is_ascii_digit() {
            return None;
        }
        Self::ALL
            .into_iter()
            .find(|item| item.name().eq_ignore_ascii_case(tag))
    }

    const ALL: [Self; 10] = [
        Self::Normal,
        Self::Bold,
        Self::Small,
        Self::Medium,
        Self::Big,
        Self::H1,
        Self::H2,
        Self::H3,
        Self::H4,
        Self::H5,
    ];
}
