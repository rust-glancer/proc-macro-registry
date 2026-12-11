macro_rules! format_value {
    ($value:literal, $($args:tt)+) => {
        format!($value, $($args)+)
    };
}

macro_rules! plain_value {
    ($value:literal) => {
        String::from($value)
    };
}

pub fn empty() -> String {
    format_args_conditional::branch_on_format_capture!(format_value, plain_value, "")
}

pub fn number() -> String {
    format_args_conditional::branch_on_format_capture!(format_value, plain_value, "{n}", n = 7)
}
