use embedded_graphics::pixelcolor::Gray8;
use mplusfonts::BitmapFont;

pub const LABEL_FONT: BitmapFont<'static, Gray8, 4> =
    mplusfonts::mplus!(1, BOLD, 12, false, 4, 8, ["Run"]);
