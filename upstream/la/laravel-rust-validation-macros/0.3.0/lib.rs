#![cfg(test)]

use laravel::validation::Validate;

#[derive(Validate)]
struct Profile {
    #[validate(required, max_length(40))]
    #[transform(lowercase)]
    name: String,
    #[serde(skip_deserializing)]
    hidden: bool,
}

#[laravel::query]
struct Filter {
    page: Option<u8>,
}

#[test]
fn validators_expose_field_navigators_and_query_fallbacks() {
    fn query<T: laravel::http::QueryInput>() {}
    let _ = Profile::declared_rules();
    let fields = <Profile as laravel::validation::__private::ValidateFields>::fields();
    let _: fn(
        _,
        &mut laravel::validation::__private::FieldPath,
    ) -> laravel::validation::__private::FieldNav<String> =
        <Profile as laravel::validation::__private::ValidateFields>::Fields::name;
    let _ = fields;
    query::<Filter>();
}

#[derive(Validate)]
struct Signup {
    #[validate(min_length(3), regex("^[a-z]+$"))]
    username: String,
}

fn signup_rules() -> laravel::validation::Rules {
    Signup::declared_rules()
}
