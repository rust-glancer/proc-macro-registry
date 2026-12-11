pub fn verify() -> tonic_build::manual::Service {
    proto::proto! {
        package example;
        codec crate::WireCodec;
        service Greeter {
            rpc SayHello (crate::Greeting) returns (stream crate::Welcome) {}
        }
    }
}
