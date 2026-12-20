use crate::environment::Environment;
use crate::{interpreter::Interpreter, statement::Statement, token::Token, value::Value};
use std::fmt;
use std::rc::Rc;

type Callable = fn(&mut Interpreter, &[Value]) -> Result<Value, anyhow::Error>;

#[derive(Debug)]
pub struct CallableFn {
    pub arity: usize,
    pub function: Callable,
}

pub trait LoxCallable: fmt::Debug {
    fn arity(&self) -> usize;
    fn call(&self, interpreter: &mut Interpreter, args: &[Value]) -> Result<Value, anyhow::Error>;
}

impl LoxCallable for CallableFn {
    fn arity(&self) -> usize {
        self.arity
    }

    fn call(&self, interpreter: &mut Interpreter, args: &[Value]) -> Result<Value, anyhow::Error> {
        (self.function)(interpreter, args)
    }
}

#[derive(Debug)]
pub struct LoxFunction {
    params: Vec<Token>,
    body: Vec<Statement>,
    closure: Rc<Environment>,
}

impl LoxCallable for LoxFunction {
    fn arity(&self) -> usize {
        self.params.len()
    }

    fn call(&self, interpreter: &mut Interpreter, args: &[Value]) -> Result<Value, anyhow::Error> {
        let env = Environment::from(self.closure.clone());
        for (tok, arg) in self.params.iter().zip(args.iter()) {
            env.define(tok.lexeme.clone(), Some(arg.clone()));
        }
        let mut local_interp = interpreter.copy_with_new_env(Rc::new(env));
        local_interp.interpret_statements(&self.body)
    }
}

impl LoxFunction {
    pub fn new(params: Vec<Token>, body: Vec<Statement>, closure: Rc<Environment>) -> LoxFunction {
        LoxFunction {
            params,
            body,
            closure,
        }
    }
}
