use hiroz::MessageTypeInfo;

#[derive(MessageTypeInfo)]
#[ros_msg(type_name = "robot_msgs/msg/Position")]
pub struct Position {
    x: f32,
    y: f32,
}

#[derive(MessageTypeInfo)]
#[ros_msg(type_name = "robot_msgs/msg/Status")]
pub struct Status {
    speed: f32,
    position: Position,
    names: Vec<String>,
    flags: [bool; 4],
}

pub fn name() -> &'static str {
    Status::type_name()
}

pub fn schema() -> Option<std::sync::Arc<hiroz::dynamic::MessageSchema>> {
    Status::message_schema()
}
