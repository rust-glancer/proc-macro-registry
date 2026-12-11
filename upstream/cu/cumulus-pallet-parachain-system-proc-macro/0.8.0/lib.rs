use cumulus_pallet_parachain_system::register_validate_block;

pub struct Runtime;
pub struct Executive;

// The std build parses both paths without exporting the runtime entry point.
register_validate_block!(Runtime = crate::Runtime, BlockExecutor = crate::Executive,);
