use tagged_types::TaggedType;

#[derive(tagged_types::Tag)]
#[implement(Default, Clone)]
#[transparent(Display)]
#[capability(inner_access, from_inner)]
pub enum HostTag {}

#[derive(tagged_types::Tag)]
#[permissive]
pub enum OpenTag {}

pub type Host = TaggedType<String, HostTag>;

pub fn default_host() -> Host {
    Host::default()
}
