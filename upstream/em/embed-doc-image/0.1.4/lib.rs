#![doc = embed_doc_image::embed_image!("crate-marker", "marker.svg")]

use embed_doc_image::embed_doc_image;

/// ![Marker][method-marker]
#[embed_doc_image("method-marker", "marker.svg")]
pub fn marker() {}
