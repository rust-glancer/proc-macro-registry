use scnr2::scanner;

scanner! {
    MyScanner {
        mode INITIAL {
            token r"\d+" => 1;
            on 1 push STRING;
        }
        mode STRING {
            token r"[a-z]+" => 2;
            on 2 pop;
        }
    }
}

pub fn check_scanner(input: &str) -> usize {
    my_scanner::MyScanner::new().find_matches(input, 0).count()
}
