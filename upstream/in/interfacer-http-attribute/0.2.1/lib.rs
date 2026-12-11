use interfacer_http::mime::Mime;
use interfacer_http::{define_from_content, define_to_content, FromContent, ToContent};

define_from_content!(FromPlainText);
define_to_content!(ToPlainText);

#[derive(FromContent, ToContent)]
pub struct Count(i32);

impl FromPlainText for Count {
    fn _from_content(
        data: Vec<u8>,
        mime: &Mime,
    ) -> Result<Self, interfacer_http::FromContentError> {
        String::from_utf8_lossy(&data)
            .parse::<i32>()
            .map(Self)
            .map_err(|error| (data, mime.clone(), error.to_string()).into())
    }
}

impl ToPlainText for Count {
    fn _to_content(&self, _: &Mime) -> Result<Vec<u8>, interfacer_http::ToContentError> {
        Ok(self.0.to_string().into_bytes())
    }
}
