use ic_cdk::{
    export_candid, heartbeat, init, inspect_message, on_low_wasm_memory, post_upgrade, pre_upgrade,
    query, update,
};

fn allow_query() -> Result<(), String> {
    Ok(())
}

#[query(guard = "allow_query", name = "lookup")]
fn read() -> u32 {
    42
}

#[update]
fn set(value: u32) -> u32 {
    value
}

#[init]
fn start() {}

#[pre_upgrade]
fn save() {}

#[post_upgrade]
fn restore() {}

#[heartbeat]
fn tick() {}

#[inspect_message]
fn inspect() {}

#[on_low_wasm_memory]
fn free_memory() {}

export_candid!();

pub fn entry_points() -> [fn(); 8] {
    [
        __canister_method_read,
        __canister_method_set,
        __canister_method_start,
        __canister_method_save,
        __canister_method_restore,
        __canister_method_tick,
        __canister_method_inspect,
        __canister_method_free_memory,
    ]
}
