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
    fn assert_output(_: impl std::future::Future<Output = snafu::Report<Cause>>) {}
    assert_output(run_async());
    let _: Option<&(dyn std::error::Error + 'static)> =
        std::error::Error::source(&MissingSelector.build());
    let _: Option<&snafu::Backtrace> = snafu::ErrorCompat::backtrace(&MissingSelector.build());
}

#[snafu::report]
fn generic_report<T: Copy>(value: T) -> Result<(), std::io::Error> {
    let _ = value;
    Ok(())
}

#[snafu::report]
pub async fn check_batch<'a, T: Copy + Send, const N: usize>(
    values: &'a [T; N],
) -> Result<(), std::io::Error> {
    let _ = values;
    Ok(())
}

#[derive(Debug, ErrorDerive)]
#[snafu(context(false))]
struct ReadFailure {
    #[snafu(source)]
    cause: std::io::Error,
    backtrace: snafu::Backtrace,
}

fn generated_conversions(cause: Cause, io: std::io::Error) {
    let _: PublicFailure = cause.into();
    let _: ReadFailure = io.into();
    let _ = check_batch(&[1u8, 2]);
}

#[derive(Debug, ErrorDerive)]
enum FileError {
    #[snafu(context(name(BadName)))]
    Invalid { path: String },
    #[snafu(context(name(ReadError)))]
    Read { source: std::io::Error },
}

fn invalid_file() -> FileError {
    BadName { path: "missing" }.build()
}
