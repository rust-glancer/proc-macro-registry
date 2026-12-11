#[cfg(test)]
use svm_unit_test::ProgramError;

#[cfg(test)]
#[svm_unit_test::svm_test(error = ProgramError::Custom(2))]
fn exact_error() -> u64 {
    2
}

#[cfg(test)]
#[svm_unit_test::svm_test(fail)]
fn any_error() -> u64 {
    1
}
