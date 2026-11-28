use std::process::ExitCode;

use anyhow::Result;
use jlox::interpreter::Interpreter;
use jlox::parser::Parser;
use jlox::scanner::Scanner;

fn run(source: Vec<char>) -> ExitCode {
    let mut scanner = Scanner::new(source);
    scanner.scan();
    let tokens = scanner.tokens();
    #[cfg(debug_assertions)]
    scanner.log();
    let mut parser = Parser::new(tokens);
    let stmts = parser.parse();
    if stmts.is_err() {
        println!("Parsing failed");
        return ExitCode::FAILURE;
    }

    let stmts = stmts.ok().unwrap();
    let mut interpreter = Interpreter::new();
    let res = interpreter.interpret_statements(&stmts);
    if res.is_err() {
        println!("{}", res.err().unwrap());
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

fn read_file(filename: &str) -> Result<String> {
    Ok(std::fs::read_to_string(filename)?)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();

    match args.len() {
        2 => {
            let filename = args[1].as_str();
            let source = read_file(filename);
            match source {
                Ok(source) => return run(source.chars().collect()),
                Err(e) => panic!("Failed to open file {}: {}", filename, e),
            }
        }
        _ => panic!("Wrong number of arguments"),
    }
}
