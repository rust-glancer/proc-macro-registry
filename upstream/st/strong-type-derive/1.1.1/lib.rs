use strong_type::StrongType;

#[derive(StrongType)]
pub struct Meter(u32);

#[derive(StrongType)]
#[strong_type(underlying = u32)]
pub struct Wrapped(Meter);

#[derive(StrongType)]
#[strong_type(conversion)]
pub struct Owner(String);

#[derive(StrongType)]
#[strong_type(custom_display)]
pub struct Degree(f64);

pub fn sample() -> (u32, String, bool) {
    (
        Wrapped::MAX.primitive(),
        Owner::from("owner").into_inner(),
        Degree::NAN.is_nan(),
    )
}
