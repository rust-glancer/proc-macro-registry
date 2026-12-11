use mockers::{Mock, Mocked};
use mockers_derive::mocked;

#[mocked]
pub trait Thermometer {
    fn read(&self) -> f64;
}

#[mocked(NetworkDouble)]
pub trait Network {
    fn send(&self, packet: u32) -> bool;
}

pub fn read_expectation(handle: &ThermometerMockHandle) -> mockers::CallMatch0<f64> {
    handle.read()
}

pub fn send_expectation(handle: &NetworkDoubleHandle) -> mockers::CallMatch1<u32, bool> {
    handle.send(42)
}

pub fn mock_traits<T: Mock<Handle = ThermometerMockHandle>>() {}

pub fn check() {
    mock_traits::<<&'static dyn Thermometer as Mocked>::MockImpl>();
}
