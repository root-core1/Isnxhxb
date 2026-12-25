pub struct Program {
    pub functions: Vec<Function>,
}

pub struct Function {
    pub name: String,
    pub body: Vec<Statement>,
}

pub enum Statement {
    Print(Expression),

    VariableDeclaration {
        name: String,
        value: Expression,
    },
}

pub enum Expression {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Variable(String),
}
