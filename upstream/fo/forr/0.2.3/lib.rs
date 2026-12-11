use forr::iff;

iff!(false || true #: pub struct Enabled;);
iff!(empty(nonempty) #: compile_error!("this item must be omitted"););

pub fn value() -> Enabled {
    Enabled
}
