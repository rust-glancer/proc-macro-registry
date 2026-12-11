#[derive(stdweb_derive::ReferenceType)]
pub struct Object(stdweb::Reference);

impl stdweb::InstanceOf for Object {
    fn instance_of(_: &stdweb::Reference) -> bool {
        true
    }
}

pub fn reference(object: &Object) -> &stdweb::Reference {
    object.as_ref()
}

#[derive(stdweb_derive::ReferenceType)]
pub struct Tagged<T: 'static>(stdweb::Reference, std::marker::PhantomData<T>);

impl<T: 'static> stdweb::InstanceOf for Tagged<T> {
    fn instance_of(_: &stdweb::Reference) -> bool {
        true
    }
}

pub fn from_reference<T: 'static>(
    reference: &stdweb::Reference,
) -> Result<Tagged<T>, stdweb::private::ConversionError> {
    <Tagged<T> as stdweb::unstable::TryFrom<&stdweb::Reference>>::try_from(reference)
}
