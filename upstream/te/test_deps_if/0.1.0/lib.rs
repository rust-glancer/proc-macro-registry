use test_deps::deps;

#[deps(Start)]
#[test]
fn start() {}

#[deps(Finish: Start)]
#[test]
fn finish() {}

#[deps(Optional)]
#[ignore]
#[test]
fn optional() {}
