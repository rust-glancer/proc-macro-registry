pub fn collected() -> Vec<i32> {
    let mut values = Vec::new();

    loop_code::repeat!(INDEX i32 2 {
        values.push(INDEX);
    });

    values
}
