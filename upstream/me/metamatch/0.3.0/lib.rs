use metamatch::metamatch;

pub enum DynVec {
    I8(Vec<i8>),
    I16(Vec<i16>),
    Empty,
}

pub fn len(input: DynVec) -> usize {
    metamatch!(match input {
        #[expand(for X in [I8, I16])]
        DynVec::X(value) => value.len(),
        DynVec::Empty => 0,
    })
}

pub enum Code {
    A,
    B,
}

pub fn number(val: Code) -> u32 {
    metamatch!(match val {
        #[expand(for X in [A, B])]
        Code::X => 0,
    })
}
