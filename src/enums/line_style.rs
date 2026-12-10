wire_enum! {
    /// Стиль разделительной линии. В JSON уходит числом в поле `lineStyle`.
    pub enum LineStyle {
        Solid = 0,
        Bold = 1,
        Dashed = 2,
        Dotted = 3,
        Double = 4,
    }
}

impl LineStyle {
    /// Разбор тега текста. `[bold]` сам по себе — шрифт, не линия.
    pub fn from_line_tag(tag: &str, has_line_tag: bool) -> Option<Self> {
        if tag.is_empty() || tag.as_bytes()[0].is_ascii_digit() {
            return None;
        }
        let style = Self::ALL
            .into_iter()
            .find(|item| item.name().eq_ignore_ascii_case(tag))?;
        if style == Self::Bold && !has_line_tag {
            return None;
        }
        Some(style)
    }

    const ALL: [Self; 5] = [
        Self::Solid,
        Self::Bold,
        Self::Dashed,
        Self::Dotted,
        Self::Double,
    ];
}
