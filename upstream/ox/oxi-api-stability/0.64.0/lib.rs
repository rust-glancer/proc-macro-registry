#[oxi_api_stability::stable(since = "0.64.0")]
pub struct Surface;

#[oxi_api_stability::unstable(feature = "provisional")]
pub struct Preview;

#[oxi_api_stability::internal]
pub struct Local;

#[oxi_api_stability::deprecated(since = "0.64.0", note = "use Surface")]
pub struct Previous;
