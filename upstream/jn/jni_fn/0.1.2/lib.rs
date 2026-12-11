use jni_fn::jni_fn;

#[jni_fn("com.example.Platform")]
pub fn greet(count: i32) -> i32 {
    count + 1
}

pub const GREET: extern "system" fn(i32) -> i32 = Java_com_example_Platform_greet;
