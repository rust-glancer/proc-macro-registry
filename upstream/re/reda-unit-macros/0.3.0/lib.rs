use reda_unit::{Time, Velocity, Voltage, u};

pub fn measurements(delay: u32) -> (Voltage, Time, Velocity) {
    (u!(1.5 V), u!(delay us), u!(2 km / s))
}
