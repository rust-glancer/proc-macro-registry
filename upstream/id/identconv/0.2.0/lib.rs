use identconv::{
    camel_strify, english_lower, english_title, english_upper, kebab_strify, lower_strify,
    pascal_strify, snake_strify, train_strify, ukebab_strify, upper_strify, usnake_strify,
};

pub const LABELS: [&str; 12] = [
    lower_strify!(HTTPServer4),
    upper_strify!(HTTPServer4),
    snake_strify!(HTTPServer4),
    usnake_strify!(HTTPServer4),
    camel_strify!(HTTPServer4),
    pascal_strify!(HTTPServer4),
    kebab_strify!(HTTPServer4),
    ukebab_strify!(HTTPServer4),
    train_strify!(HTTPServer4),
    english_lower!(HTTPServer4),
    english_upper!(HTTPServer4),
    english_title!(HTTPServer4),
];
