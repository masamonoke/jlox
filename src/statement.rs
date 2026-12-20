use crate::{expression::Expression, token::Token};

#[derive(Debug, Clone)]
pub enum Statement {
    Expression(Expression),
    Print(Expression),
    VarDecl(Token, Option<Expression>),
    Block(Vec<Statement>),
    If(Expression, Box<Statement>, Option<Box<Statement>>),
    While(Expression, Box<Statement>),
    Function(Token, Vec<Token>, Box<Statement>),
    Return(Token, Option<Expression>),
}
