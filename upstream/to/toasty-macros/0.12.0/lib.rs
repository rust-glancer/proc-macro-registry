#[derive(toasty::Model)]
struct User {
    #[key]
    id: i64,
    name: String,
    active: bool,
}

pub fn builders(id: i64, name: &str) {
    let _ = toasty::create!(User { id: id, name: name });
    let _ = toasty::create!(User { id, name });
    let _ = toasty::query!(User);
    let _ = toasty::query!(User FILTER .name == #(name.to_owned()));
    let _ = toasty::query!(User ORDER BY .name DESC);

    let mut user = User {
        id,
        name: name.to_owned(),
        active: true,
    };
    let _ = toasty::update!(user {
        active: !user.active
    });
}
