pub fn option_check(source: Option<u32>) -> u32 {
    macrofied_toolbox::option! {
        @when source;
        @some (value) => { value }
        @none { 0 }
    }
}

pub fn result_check(source: Result<u32, u32>) -> u32 {
    macrofied_toolbox::result! {
        @when source;
        @ok (value) => { value }
        @error { err }
    }
}
