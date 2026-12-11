use red_asn1::{GeneralString, Integer};
use red_asn1_derive::{Choice, Sequence};

#[derive(Sequence, Default)]
#[seq(application_tag = 1)]
pub struct Record {
    #[seq_field(context_tag = 2, implicit)]
    pub id: Integer,
}

#[derive(Choice)]
pub enum Entry {
    #[choice_field(context_tag = 3, implicit)]
    Id(Integer),
    Label(GeneralString),
}

impl Default for Entry {
    fn default() -> Self {
        Self::Id(Integer::from(0))
    }
}
