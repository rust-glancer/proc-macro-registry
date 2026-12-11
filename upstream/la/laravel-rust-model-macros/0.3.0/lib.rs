#![cfg(test)]

use laravel::{
    model::{Fill, FillRef, model},
    search::Document,
};

#[model(table = "members")]
pub struct Member {
    pub id: i64,
    pub email: String,
}

#[derive(Fill)]
#[fills(Member)]
struct Update {
    #[fill(column = "email")]
    address: String,
    #[fill(skip)]
    ignored: bool,
}

#[derive(Document)]
struct Index {
    #[search(prefix, weight = 2)]
    name: String,
}

#[test]
fn column_and_builder_types_are_generated() {
    let _: laravel::model::Column<Member, String> = Member::email;
    let _: fn() -> MemberCreate = Member::create;
    let _: fn() -> laravel::db::Builder<Member> = Member::query;
    fn fill<T: Fill<Member> + FillRef<Member>>() {}
    fill::<Update>();
    let _ = <Index as laravel::search::__Document>::__FIELDS;
}

#[laravel::model::join_row(table = "member_roles")]
pub struct MemberRole {
    pub rank: u16,
    pub active: bool,
}

fn join_columns_and_values() {
    let _: laravel::model::Column<MemberRole, u16> = MemberRole::rank;
    let _: laravel::model::JoinValues<MemberRole> =
        MemberRole::values().rank(1_u16).active(true).into();
}

#[laravel::model::factory(Member)]
pub struct MemberFactory;

impl MemberFactory {
    fn definition(_: &mut laravel::model::Faker) -> MemberCreate {
        Member::create().email("member@example.com")
    }
}

fn factory_entrypoints() {
    let _: MemberCreate = Member::factory().create();
    let _: laravel::model::Many<Member> = Member::factory().count(2);
}
