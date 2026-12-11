#[swift_bridge::bridge(swift_bridge_path = swift_bridge)]
pub mod ffi {
    #[swift_bridge(swift_repr = "struct")]
    struct Point {
        x: i32,
    }

    extern "Rust" {
        fn transform(point: Point) -> Point;
    }

    extern "Swift" {
        fn notify();
    }
}

pub fn transform(point: ffi::Point) -> ffi::Point {
    ffi::Point { x: point.x + 1 }
}

#[swift_bridge::bridge]
pub mod enum_ffi {
    enum Mode {
        Draft,
        Published,
    }
}

pub fn round_trip_mode(mode: enum_ffi::Mode) -> enum_ffi::Mode {
    mode.into_ffi_repr().into_rust_repr()
}
