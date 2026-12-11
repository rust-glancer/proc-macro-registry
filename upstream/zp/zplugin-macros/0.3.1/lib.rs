use zplugin::AbiValue;

#[zplugin::abi_type(id = "witness.point", version = 1)]
#[derive(Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[zplugin::abi_type(id = "witness.axis", version = 1)]
#[derive(Clone, Copy)]
pub enum Axis {
    Horizontal,
    Vertical = 3,
}

#[zplugin::interface(id = "witness.calculator", version = 1)]
pub trait Calculator {
    fn read(&self, point: Point, axis: Axis) -> zplugin::Result<i32>;
    fn reset(&mut self) -> zplugin::Result<()>;
}

#[zplugin::interface(id = "witness.snapshot", version = 1)]
pub trait Snapshot {
    fn capture(&self) -> zplugin::Result<zplugin::OwnedBytes>;
}

pub fn check_value() -> zplugin::Result<i32> {
    let point = Point { x: 3, y: 4 };
    Ok(Point::from_wire(point.into_wire())?.y)
}

pub fn write_header(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    CalculatorApi::write_c_header(writer)
}

pub fn call_proxy(proxy: &mut CalculatorProxy<'_>) -> zplugin::Result<i32> {
    proxy.reset()?;
    proxy.read(Point { x: 3, y: 4 }, Axis::Vertical)
}

pub fn capture<'lib>(proxy: &mut SnapshotProxy<'lib>) -> zplugin::Result<zplugin::Buffer<'lib>> {
    proxy.capture()
}
