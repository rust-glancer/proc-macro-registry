macro_rules! production {
    ($name:ident : $output:ident -> ($input:ty), |($value:pat_param)| $body:expr) => {
        #[allow(non_snake_case)]
        pub fn $name($value: $input) -> $output {
            $body
        }
    };
}

pub struct Word;
pub struct Punctuation;

#[semasia_auto_productions::auto_productions]
pub enum Expr {
    Name(Word),
    Empty(#[hide] Punctuation),
    #[skip]
    Missing,
}
