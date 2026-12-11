use autometrics::objectives::Objective;
use autometrics::{ResultLabels, autometrics};

const API: Objective = Objective::new("api");

#[derive(ResultLabels)]
pub enum Outcome {
    Accepted,
    #[label(result = "error")]
    Rejected,
}

fn failed(result: &Outcome) -> bool {
    matches!(result, Outcome::Rejected)
}

#[autometrics(track_concurrency, objective = API, error_if = failed)]
pub fn request(authorized: bool) -> Outcome {
    if authorized {
        Outcome::Accepted
    } else {
        Outcome::Rejected
    }
}

#[derive(ResultLabels)]
pub enum DetailedOutcome {
    #[label(result = "ok")]
    Accepted { value: u64 },
    #[label(result = "error")]
    Rejected(u64),
}

pub fn label(outcome: &DetailedOutcome) -> Option<&'static str> {
    autometrics::__private::GetLabels::__autometrics_get_labels(outcome)
}
