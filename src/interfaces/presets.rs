enum ModelPreset {
    StalwartMallard,
    RubberDucky,
    SillyGoose,
}

impl ModelPreset {
    fn description(&self) -> &'static str {
        match self {
            Self::StalwartMallard => {
                "Strict, uncompromising, Apollonian, principled. For repetitive and verifiable tasks."
            }
            Self::RubberDucky => {
                "Neutral, non judgemental, balanced. The perfect debugging companion."
            }
            Self::SillyGoose => {
                "Creative, rapturous, Dionysian, chaotic. For creative tasks or more niche solutions."
            }
        }
    }
}
