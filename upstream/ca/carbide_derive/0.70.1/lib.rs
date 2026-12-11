use carbide_core::prelude::{
    CommonWidget, Dimensions, Flags, GlobalState, Point, Uuid, WidgetIter, WidgetIterMut,
};
use carbide_core::widget::{ChildRender, SingleChildLayout};
use carbide_core::Widget;

#[derive(Clone, Widget)]
pub struct Placeholder {
    id: Uuid,
    position: Point,
    dimensions: Dimensions,
}

impl SingleChildLayout for Placeholder {
    fn flexibility(&self) -> u32 {
        0
    }
}

impl ChildRender for Placeholder {}

impl<GS: GlobalState> CommonWidget<GS> for Placeholder {
    fn get_id(&self) -> Uuid {
        self.id
    }
    fn get_flag(&self) -> Flags {
        Flags::SPACER
    }
    fn get_children(&self) -> WidgetIter<GS> {
        WidgetIter::Empty
    }
    fn get_children_mut(&mut self) -> WidgetIterMut<GS> {
        WidgetIterMut::Empty
    }
    fn get_proxied_children(&mut self) -> WidgetIterMut<GS> {
        WidgetIterMut::Empty
    }
    fn get_position(&self) -> Point {
        self.position
    }
    fn set_position(&mut self, position: Point) {
        self.position = position;
    }
    fn get_dimension(&self) -> Dimensions {
        self.dimensions
    }
    fn set_dimension(&mut self, dimensions: Dimensions) {
        self.dimensions = dimensions;
    }
}
