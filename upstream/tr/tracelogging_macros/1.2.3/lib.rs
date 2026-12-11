use tracelogging::{define_provider, write_event, Provider};

define_provider!(
    APP,
    "My.Company",
    group_id("20cf46dd-3b90-476c-94e9-4e74bbc30e31")
);

pub fn provider() -> &'static Provider {
    &APP
}

pub fn record(user: &str, count: u32) -> u32 {
    const KEY: u64 = 0x1;
    write_event!(
        APP,
        "Start",
        level(Warning),
        keyword(KEY),
        str8("User", user),
        u32("Count", &count),
    )
}
