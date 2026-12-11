use std::collections::BTreeMap;

pub struct Context {
    pub entries: BTreeMap<&'static str, &'static str>,
}

pub fn register(context: &mut Context) {
    multicall::multicall! {
        &mut context.entries:
        insert("alpha", "first");
        insert("beta", "second");
    }
}

pub fn count(config: &Context) -> usize {
    let result;
    multicall::multicall! {
        &config:
        set result = entries.len();
    }
    result
}
