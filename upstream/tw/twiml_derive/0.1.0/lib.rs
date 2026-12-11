type TwilioError = xml::writer::Error;

pub trait ToTwiML {
    fn write_xml(&self, writer: &mut xml::writer::EventWriter<Vec<u8>>) -> Result<(), TwilioError>;
}

#[derive(twiml_derive::ToTwiML)]
pub struct Say {
    #[xml(attribute = "voice")]
    pub voice: Option<String>,
    #[xml(content)]
    pub text: String,
}

#[derive(twiml_derive::ToTwiML)]
pub struct Response {
    #[xml(content)]
    pub children: Vec<Say>,
}
