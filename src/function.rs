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
}

impl LoxCallable for LoxFunction {
    fn arity(&self) -> usize {
        self.params.len()
    }

    fn call(&self, interpreter: &mut Interpreter, args: &[Value]) -> Result<Value, anyhow::Error> {
        let env = Rc::new((*interpreter.env).clone());
        for i in 0..self.params.len() {
            env.define(self.params[i].lexeme.clone(), Some(args[i].clone()));
        }
        let mut local_interp = interpreter.copy_with_new_env(env);
        return local_interp.interpret_statements(&self.body);
    }
}

impl LoxFunction {
    pub fn new(params: Vec<Token>, body: Vec<Statement>) -> LoxFunction {
        LoxFunction { params, body }
    }
}
