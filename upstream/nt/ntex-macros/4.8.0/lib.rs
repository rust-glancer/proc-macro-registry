#[ntex::web::get("/items")]
async fn list() -> String {
    "items".to_owned()
}

#[ntex::web::post("/items")]
async fn create() -> String {
    "created".to_owned()
}

pub fn routes() {
    let _app = ntex::web::App::new().service(list).service(create);
}

#[ntex::main(timer_resolution = 2)]
#[inline]
pub async fn run() -> u32 {
    1
}

#[ntex::test]
#[test]
#[ignore]
async fn check_runtime() {
    assert_eq!(1, 1);
}
