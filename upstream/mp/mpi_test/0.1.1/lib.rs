#[mpi_test::mpi_test(np = [2, 4])]
fn parallel_examples() {
    assert_eq!(3 + 4, 7);
}

#[mpi_test::mpi_test(np = 2)]
fn fixed_count() {
    assert_eq!(1 + 2, 3);
}
