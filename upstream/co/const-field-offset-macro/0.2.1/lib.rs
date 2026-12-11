use cfo::{AllowPin, FieldOffset, FieldOffsets, PinnedDrop};
use const_field_offset as cfo;
use core::pin::Pin;

#[repr(C)]
#[derive(FieldOffsets)]
pub struct Component {
    pub width: u32,
    depth: i16,
}

pub const WIDTH: FieldOffset<Component, u32> = Component::FIELD_OFFSETS.width();

#[repr(C)]
#[derive(FieldOffsets)]
#[pin_drop]
#[const_field_offset(crate::cfo)]
pub struct PinnedComponent {
    pub width: u32,
}

impl PinnedDrop for PinnedComponent {
    fn drop(self: Pin<&mut Self>) {}
}

pub const PINNED_WIDTH: FieldOffset<PinnedComponent, u32, AllowPin> =
    PinnedComponent::FIELD_OFFSETS.width();
