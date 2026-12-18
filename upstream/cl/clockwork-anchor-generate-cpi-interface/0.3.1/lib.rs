clockwork_anchor_gen::generate_cpi_interface!(idl_path = "sample.json");

anchor_lang::declare_id!("11111111111111111111111111111111");

pub fn model(value: u64) -> typedefs::Count {
    typedefs::Count { value }
}
