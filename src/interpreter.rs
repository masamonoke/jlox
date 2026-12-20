use std::{
    cell::RefCell,
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    environment::{self, Environment},
    expression::Expression,
    function::{CallableFn, LoxFunction},
    statement::Statement,
    token::{Literal, Token, TokenType},
    value::{Number, Value},
};
use anyhow::{anyhow, Result};

pub struct Interpreter {
    pub env: Rc<environment::Environment>,
    pub is_return: bool,
    pub ret_value: Value,
    out: Rc<RefCell<Vec<String>>>,
}

// TODO: add more info to errors like line where it happend and so on
impl Interpreter {
    pub fn new() -> Interpreter {
        let interp = Interpreter {
            env: Rc::new(Environment::new()),
            is_return: false,
            ret_value: Value::Nil,
            out: Rc::new(RefCell::new(vec![])),
        };
        let clock_builtin = Value::Callable(Rc::new(CallableFn {
            arity: 0,
            function: |_, __| {
                let seconds = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("system time is before unix epoch")
                    .as_secs_f32();
                Ok(Value::Number(seconds))
            },
        }));
        interp.env.define("clock".to_string(), Some(clock_builtin));

        interp
    }

    pub fn copy_with_new_env(&mut self, env: Rc<environment::Environment>) -> Interpreter {
        Interpreter {
            env,
            is_return: false,
            ret_value: Value::Nil,
            out: self.out.clone(),
        }
    }

    pub fn interpret_statements(
        &mut self,
        statements: &Vec<Statement>,
    ) -> Result<Value, anyhow::Error> {
        for stmt in statements {
            self.execute(stmt)?;
            if self.is_return {
                break;
            }
        }

        Ok(self.ret_value.clone())
    }

    fn execute(&mut self, statement: &Statement) -> Result<(), anyhow::Error> {
        match statement {
            Statement::Expression(expr) => {
                self.evaluate(expr)?;
            }
            Statement::Print(expr) => {
                let value = self.evaluate(expr)?;
                let str = stringify(value)?;
                println!("{}", str);
                self.out.borrow_mut().push(str);
            }
            Statement::VarDecl(token, initializer) => {
                let mut value: Option<Value> = None;
                if initializer.is_some() {
                    value = Some(self.evaluate(initializer.as_ref().unwrap())?);
                }

                self.env.define(token.lexeme.clone(), value);
            }
            Statement::Block(list) => {
                self.execute_block(list, Environment::from(self.env.clone()))?;
            }
            Statement::If(cond, then_scope, else_scope) => {
                if let Value::Bool(cond_res) = self.evaluate(cond)? {
                    if cond_res {
                        let _ = self.execute(then_scope.as_ref());
                    } else if else_scope.is_some() {
                        let _ = self.execute(else_scope.as_ref().unwrap().as_ref());
                    }
                }
            }
            Statement::While(cond, body) => {
                while is_truthy(&self.evaluate(cond)?) {
                    self.execute(body)?;
                }
            }
            Statement::Function(name, args, body) => {
                if let Statement::Block(stmts) = body.as_ref() {
                    let closure = Rc::new(Environment::from(self.env.clone()));
                    let func = LoxFunction::new(args.clone(), stmts.to_vec(), closure);
                    self.env
                        .define(name.lexeme.clone(), Some(Value::Callable(Rc::new(func))));
                }
            }
            Statement::Return(_, ret_expr) => {
                self.is_return = true;
                if let Some(ret_expr) = ret_expr {
                    self.ret_value = self.evaluate(ret_expr)?;
                }
            }
        }

        Ok(())
    }

    fn execute_block(
        &mut self,
        stmts: &Vec<Statement>,
        env: Environment,
    ) -> Result<(), anyhow::Error> {
        let prev_env = self.env.clone();
        self.env = Rc::new(env);
        for stmt in stmts {
            self.execute(stmt)?;
            if self.is_return {
                break;
            }
        }
        self.env = prev_env;
        Ok(())
    }

    fn evaluate(&mut self, expr: &Expression) -> Result<Value> {
        match expr {
            Expression::Binary(lhs, op, rhs) => self.binary(lhs, rhs, &op.typ),
            Expression::Unary(lexeme, rhs) => self.unary(lexeme, rhs),
            Expression::Grouping(group) => self.evaluate(group),
            Expression::Literal(lit) => literal(lit),
            Expression::Variable(token) => {
                if !self.env.contains(&token.lexeme) {
                    return Err(anyhow!("Undefined symbol '{}", &token.lexeme));
                }

                let value = self.env.get(&token.lexeme);
                if let Some(value) = value {
                    return Ok(value);
                }
                Err(anyhow!(
                    "Usage of uninitialized variable '{}'",
                    &token.lexeme
                ))
            }
            Expression::Assign(tok, expr) => {
                if !self.env.contains(&tok.lexeme) {
                    return Err(anyhow!("{} is not declared", &tok.lexeme));
                }

                let rhs = self.evaluate(expr);
                if let Ok(rhs) = rhs {
                    let is_updated = self.env.update(tok.lexeme.clone(), Some(rhs.clone()));
                    assert!(is_updated);
                    return Ok(rhs);
                }

                Err(anyhow!("{}", rhs.err().unwrap()))
            }
            Expression::Logical(lhs_ptr, op, rhs_ptr) => {
                let lhs = self.evaluate(lhs_ptr)?;
                let is_left = is_truthy(&lhs);
                match op.typ {
                    TokenType::Or if is_left => Ok(lhs),
                    TokenType::And if !is_left => Ok(lhs),
                    _ => self.evaluate(rhs_ptr),
                }
            }
            Expression::Call(callee_expr, _, args_exprs) => {
                let callee = self.evaluate(callee_expr)?;
                let mut args = vec![];
                for arg in args_exprs {
                    args.push(self.evaluate(arg)?);
                }

                if let Value::Callable(callable) = callee {
                    assert!(callable.arity() == args.len());
                    Ok(callable.call(self, &args)?)
                } else {
                    Err(anyhow!("failed to get callable"))
                }
            }
        }
    }

    fn binary(&mut self, lhs: &Expression, rhs: &Expression, typ: &TokenType) -> Result<Value> {
        let left = self.evaluate(lhs);
        let right = self.evaluate(rhs);

        if let Some(left_err) = left.as_ref().err() {
            return Err(anyhow!("{}", left_err));
        }

        if let Some(right_err) = right.as_ref().err() {
            return Err(anyhow!("{}", right_err));
        }

        let left = left.unwrap();
        let right = right.unwrap();

        let handle_num = |f: fn(Number, Number) -> Number, error: anyhow::Error| -> Result<Value> {
            if let Value::Number(left) = left {
                if let Value::Number(right) = right {
                    return Ok(Value::Number(f(left, right)));
                }
            }

            Err(error)
        };

        let handle_bool = |f: fn(Number, Number) -> bool| -> Result<Value> {
            if let Value::Number(left) = left {
                if let Value::Number(right) = right {
                    return Ok(Value::Bool(f(left, right)));
                }
            }

            Err(anyhow!("Undefined op"))
        };

        match typ {
            TokenType::Minus => {
                handle_num(|left, right| left - right, anyhow!("Failed to map minus"))
            }
            TokenType::Slash => handle_num(
                |left, right| left / right,
                anyhow!("Failed to map division"),
            ),
            TokenType::Star => handle_num(
                |left, right| left * right,
                anyhow!("Failed to map multiply"),
            ),
            TokenType::Plus => {
                if let Value::Number(_) = left {
                    return handle_num(|left, right| left + right, anyhow!("Failed to map plus"));
                }

                if let Value::String(left) = left {
                    if let Value::String(right) = right {
                        return Ok(Value::String(left + &right));
                    }
                }

                Err(anyhow!("Failed to map plus operator"))
            }
            TokenType::Greater => handle_bool(|left, right| left > right),
            TokenType::GreaterEqual => handle_bool(|left, right| left >= right),
            TokenType::Less => handle_bool(|left, right| left < right),
            TokenType::LessEqual => handle_bool(|left, right| left <= right),
            TokenType::NotEqual => handle_bool(|left, right| left != right),
            TokenType::EqualEqual => handle_bool(|left, right| left == right),
            _ => todo!(),
        }
    }

    fn unary(&mut self, lexeme: &Token, rhs: &Expression) -> Result<Value> {
        let right = self.evaluate(rhs);

        if right.is_err() {
            return Err(anyhow!("error"));
        }

        let right = right.unwrap();

        match lexeme.typ {
            TokenType::Minus => {
                if let Value::Number(right) = right {
                    return Ok(Value::Number(-right));
                }

                Err(anyhow!("Not a number"))
            }
            TokenType::Not => {
                if let Value::Bool(right) = right {
                    return Ok(Value::Bool(!right));
                }

                Err(anyhow!("Not a boolean"))
            }
            _ => todo!(),
        }
    }

    pub fn output(&self) -> String {
        return self.out.borrow().join("\n");
    }
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

fn stringify(obj: Value) -> Result<String> {
    match obj {
        Value::String(s) => Ok(s),
        Value::Bool(b) => Ok(b.to_string()),
        Value::Nil => Ok("nil".to_string()),
        Value::Number(n) => Ok(n.to_string()),
        // TODO: add name to trait
        Value::Callable(_) => Ok("func".to_string()),
    }
}

fn literal(lit: &Literal) -> Result<Value> {
    match lit {
        Literal::Number(n) => Ok(Value::Number(*n)),
        Literal::String(s) => Ok(Value::String(s.clone())),
        Literal::Bool(b) => Ok(Value::Bool(*b)),
        Literal::Nil => Ok(Value::Nil),
    }
}

fn is_truthy(val: &Value) -> bool {
    match val {
        Value::Bool(b) => *b,
        // TODO: probably need to compare delta with epsilon or use separate type for floats
        Value::Number(n) => *n != 0.0,
        Value::String(s) => !s.is_empty(),
        Value::Nil => false,
        // TODO: when this can happen?
        Value::Callable(_) => true,
    }
}
