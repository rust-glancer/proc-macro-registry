use cucumber_thirtyfour_worlder::worlder;

#[worlder]
pub struct AppWorld;

pub fn driver(world: &AppWorld) -> &thirtyfour::WebDriver {
    world.driver()
}
