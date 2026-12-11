use jvm_macro::jvm_object;
use serde::{Deserialize, Serialize};
use std::any::Any;

pub trait Serializable: Sized {
    type Item1;
    type Item2;
    type Item3;
    type Item4;
    type Item5;

    fn java_class_name(&self) -> String;
    fn serial_version_uid(&self) -> u64;
    fn get_field<T: Any + Clone + 'static>(object: &Self, field: &str) -> T;
    fn set_field<T: Any + Clone + 'static>(object: &mut Self, field: &str, value: T);
    fn get_fields(&self) -> Vec<(String, String, i32)>;
    fn get_item1(&self) -> Option<&Self::Item1>;
    fn get_item2(&self) -> Option<&Self::Item2>;
    fn get_item3(&self) -> Option<&Self::Item3>;
    fn get_item4(&self) -> Option<&Self::Item4>;
    fn get_item5(&self) -> Option<&Self::Item5>;
}

#[jvm_object(org.example.Counter, 17)]
pub struct Counter {
    pub value: i32,
}
