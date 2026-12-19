#[derive(serde::Deserialize, serde::Serialize, PartialEq)]
pub enum Category {
    Phone,
    Tablet,
    Laptop,
    Tv,
    Pc,
    Console,
    Server,
    Other
}

impl std::fmt::Display for Category {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Category::Phone   => write!(f, "phone"),
            Category::Laptop  => write!(f, "laptop"),
            Category::Other   => write!(f, "other device"),
            Category::Pc      => write!(f, "personal computer"),
            Category::Console => write!(f, "console"),
            Category::Server  => write!(f, "server"),
            Category::Tablet  => write!(f, "tablet"),
            Category::Tv      => write!(f, "television")
        }
    }
}
