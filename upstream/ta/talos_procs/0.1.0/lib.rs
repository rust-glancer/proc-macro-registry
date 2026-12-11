use talos_procs::model;

#[model("f64")]
pub fn score(parameters: &[f64]) {
    target += -parameters[0] * parameters[0];
}
