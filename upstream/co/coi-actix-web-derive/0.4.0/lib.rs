#[derive(coi::Inject)]
struct Service {
    prefix: &'static str,
}

#[coi_actix_web::inject]
async fn greet(#[inject] service: Arc<Service>, input: actix_web::web::Path<String>) -> String {
    format!("{} {}", service.prefix, input.into_inner())
}

pub fn route() -> actix_web::Route {
    actix_web::web::get().to(greet)
}
