use flowrs::connection::{Input, Output, RuntimeConnectable};
use std::{any::Any, rc::Rc};

#[derive(flowrs_derive::Connectable)]
pub struct Node<T, U> {
    #[input]
    pub source: Input<T>,
    #[output]
    pub sink: Output<U>,
}
