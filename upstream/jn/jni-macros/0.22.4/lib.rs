use jni::errors::Error;
use jni::objects::{JClass, JObject};
use jni::signature::{FieldSignature, MethodSignature};
use jni::strings::JNIStr;
use jni::sys::jint;
use jni::{
    Env, EnvUnowned, NativeMethod, jni_cstr, jni_mangle, jni_sig, jni_sig_cstr, jni_sig_jstr,
    jni_sig_str, jni_str, native_method,
};
use std::ffi::CStr;

use jni as runtime;

pub const METHOD: MethodSignature<'static, 'static> = jni_sig!((a: jint, b: jboolean) -> void);
pub const FIELD: FieldSignature<'static> = jni_sig!(jni = crate::runtime, jint);
pub const FIELD_NAME: &str = jni_sig_str!("(I)V");
pub const C_SIGNATURE: &CStr = jni_sig_cstr!(jni = crate::runtime, sig = (jint) -> void);
pub const JAVA_SIGNATURE: &JNIStr = jni_sig_jstr!(jni = crate::runtime, sig = java.lang.String);
pub const JAVA_NAME: &JNIStr = jni_str!(jni = crate::runtime, "item", 42);
pub const C_NAME: &CStr = jni_cstr!("item", 42);

pub const ADD_METHOD: NativeMethod<'static> = native_method! {
    jni = crate::runtime,
    java_type = "com.example.Calculator",
    extern fn add(a: jint, b: jint) -> jint,
};

fn add(_env: &mut Env<'_>, _this: JObject<'_>, a: jint, b: jint) -> Result<jint, Error> {
    Ok(a + b)
}

#[jni_mangle("examples.Counter", "readValue", "(I)I")]
pub fn read_value(_env: EnvUnowned<'_>, _class: JClass<'_>, n: jint) -> jint {
    n
}

pub const RUST_ABI: extern "system" fn(EnvUnowned<'_>, JClass<'_>, jint) -> jint = read_value;

#[jni_mangle("examples.Counter", "readUnsafe", "(I)I")]
pub unsafe extern "system" fn read_unsafe(
    _env: EnvUnowned<'_>,
    _class: JClass<'_>,
    n: jint,
) -> jint {
    n
}

pub const UNSAFE_ABI: unsafe extern "system" fn(EnvUnowned<'_>, JClass<'_>, jint) -> jint =
    read_unsafe;
