use capacity_builder::{CapacityDisplay, StringAppendable, StringBuilder, StringType};

#[derive(CapacityDisplay)]
pub struct Counter(u32);

impl<'a> StringAppendable<'a> for &'a Counter {
    fn append_to_builder<TString: StringType>(self, builder: &mut StringBuilder<'a, TString>) {
        builder.append(self.0);
    }
}
