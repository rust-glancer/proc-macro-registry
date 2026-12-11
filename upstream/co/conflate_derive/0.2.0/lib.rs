//! Field strategies override the struct default, and a skipped field keeps its original value.

#[derive(conflate::Merge)]
#[merge(strategy = replace)]
pub struct Settings {
    pub inherited: u32,
    #[merge(strategy = add)]
    pub custom: u32,
    #[merge(skip)]
    pub unchanged: u32,
}

#[derive(conflate::Merge)]
pub struct Outer(pub Settings);

fn replace(left: &mut u32, right: u32) {
    *left = right;
}

fn add(left: &mut u32, right: u32) {
    *left += right;
}

#[test]
fn merges_each_field_with_its_effective_strategy() {
    use conflate::Merge;

    let mut left = Outer(Settings {
        inherited: 1,
        custom: 2,
        unchanged: 3,
    });
    left.merge(Outer(Settings {
        inherited: 10,
        custom: 20,
        unchanged: 30,
    }));
    assert_eq!(left.0.inherited, 10);
    assert_eq!(left.0.custom, 22);
    assert_eq!(left.0.unchanged, 3);
}
