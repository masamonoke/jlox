pub mod environment;
pub mod error;
pub mod expression;
pub mod function;
pub mod interpreter;
pub mod parser;
pub mod scanner;
pub mod statement;
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
pub mod token;
pub mod value;
