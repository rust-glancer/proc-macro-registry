use tsify_next::{Tsify, declare};

#[derive(Tsify)]
#[tsify(type_prefix = "Js")]
pub struct ViewModel<T> {
    #[tsify(type = "string")]
    pub value: T,
}

#[declare(type_suffix = "Type")]
pub struct Model {
    pub key: String,
}

pub const VIEW: &str = ViewModel::<String>::DECL;
pub const ITEM: &str = Model::DECL;

#[derive(Tsify, serde::Serialize, serde::Deserialize)]
#[tsify(into_wasm_abi, from_wasm_abi)]
pub struct Wire {
    pub key: String,
}

pub fn check_wasm_abi() {
    fn assert_abi<T: wasm_bindgen::convert::IntoWasmAbi + wasm_bindgen::convert::FromWasmAbi>() {}
    assert_abi::<Wire>();
}
