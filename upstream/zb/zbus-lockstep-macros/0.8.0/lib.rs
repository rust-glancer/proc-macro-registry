use zbus::Type;
use zbus_lockstep::validate;

#[validate(xml: "fixture", interface: "org.example.Node", signal: "RemoveNode")]
#[derive(Type)]
pub struct RemoveNodeSignal {
    pub name: String,
}
