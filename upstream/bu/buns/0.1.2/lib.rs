buns::compose! {
    pub const ^0: u32 = ^1;
    #FIRST^1 #SECOND^2
}

pub fn answer() -> u32 {
    buns::sandwich!(^0 #FIRST) + SECOND
}
