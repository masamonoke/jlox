use std::rc::Rc;

use crate::function::LoxCallable;

pub type Number = f32;

#[derive(Clone, Debug)]
pub enum Value {
    Bool(bool),
    Number(Number),
    String(String),
    Callable(Rc<dyn LoxCallable>),
    Nil,
}
