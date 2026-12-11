#[derive(tag_api_problem_details_derive::ProblemError)]
#[problem(namespace = "api")]
pub enum Failure {
    #[problem(status = 404, code = "missing", title = "Missing")]
    Missing,
    #[problem(status = 400)]
    Request { message: String },
}
