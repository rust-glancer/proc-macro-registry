#![allow(dead_code)]

use snafu::{Snafu as ErrorDerive, prelude::*};

#[derive(Debug, ErrorDerive)]
enum Cause {
    #[snafu(context(name(MissingSelector)), visibility(pub))]
    Missing,
}

#[derive(Debug, ErrorDerive)]
enum Failure {
    #[snafu(transparent)]
    Underlying { source: Cause },
}

#[derive(Debug, ErrorDerive)]
struct PublicFailure(Failure);

#[snafu::report]
fn run() -> Result<(), PublicFailure> {
    let cause: Cause = MissingSelector.build();
    Err(Failure::from(cause).into())
}

#[snafu::report]
async fn run_async() -> Result<(), Cause> {
    MissingSelector.fail()
}

fn generated() {
    let _: snafu::Report<PublicFailure> = run();
    let _: impl std::future::Future<Output = snafu::Report<Cause>> = run_async();
    let _: Option<&(dyn std::error::Error + 'static)> =
        std::error::Error::source(&MissingSelector.build());
    let _: Option<&snafu::Backtrace> = snafu::ErrorCompat::backtrace(&MissingSelector.build());
}

#[snafu::report]
fn generic_report<T: Copy>(value: T) -> Result<(), std::io::Error> {
    let _ = value;
    Ok(())
}
