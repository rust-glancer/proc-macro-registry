use mqtt_macro::MqttItem;

#[derive(Debug, MqttItem)]
pub enum Event {
    #[mqtt_item(topic = "state/<id>", payload = "<name>")]
    Changed { id: u32, name: String },
}
