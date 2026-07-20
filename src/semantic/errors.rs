#[derive(Debug, Clone, PartialEq)]
pub enum SemanticError {
    RedeclaredVariable { name: String },
    UndeclaredVariable { name: String },
}

impl std::fmt::Display for SemanticError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SemanticError::RedeclaredVariable { name } => {
                write!(f, "Error semántico: La variable '{}' ya fue declarada en este ámbito.", name)
            }
            SemanticError::UndeclaredVariable { name } => {
                write!(f, "Error semántico: La variable '{}' no ha sido declarada.", name)
            }
        }
    }
}