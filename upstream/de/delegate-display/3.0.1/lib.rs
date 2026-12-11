use delegate_display::{DelegateDebug, DelegateDisplay, DelegateFmt};

#[derive(DelegateFmt)]
#[dfmt(ddebug, ddisplay, dbinary)]
pub struct Render(#[dany] pub u8, #[dbinary] pub u8);

#[derive(DelegateDebug)]
pub enum Value {
    Empty,
    Text(String),
    Number { code: u32 },
}

#[derive(DelegateDisplay)]
#[ddisplay(delegate_to(str))]
pub struct Label(pub String);
