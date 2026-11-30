/// Два состояния мира на демонстрационной площадке «Дороги через Отражения».
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reflection {
    #[default]
    Amber,
    Shadow,
}

impl Reflection {
    pub fn other(self) -> Self {
        match self {
            Self::Amber => Self::Shadow,
            Self::Shadow => Self::Amber,
        }
    }
}

/// Результат попытки сменить Отражение.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchResult {
    Switched,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reflections_swap_between_two_states() {
        assert_eq!(Reflection::Amber.other(), Reflection::Shadow);
        assert_eq!(Reflection::Shadow.other(), Reflection::Amber);
        assert_eq!(Reflection::default(), Reflection::Amber);
    }
}
