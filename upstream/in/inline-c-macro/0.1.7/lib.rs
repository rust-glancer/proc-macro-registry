pub fn c_assertion() -> inline_c::Assert {
    inline_c::assert_c! {
        int main(void) { return 0; }
    }
}

pub fn cxx_assertion() -> inline_c::Assert {
    inline_c::assert_cxx! {
        int main() { auto answer = 0; return answer; }
    }
}
