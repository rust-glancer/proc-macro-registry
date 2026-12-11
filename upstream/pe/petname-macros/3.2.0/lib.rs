#![allow(dead_code)]

fn check() {
    let _: petname::lang::english::Petnames<'static> = petname::english!("words/english");
    let _: petname::lang::english::Petnames<'static> = petname::petnames!(
        adjectives = "words/english/adjectives.txt",
        adverbs = "words/english/adverbs.txt",
        nouns = "words/english/nouns.txt",
    );
    let _: petname::lang::turkish::Petnames<'static> = petname::turkish!("words/turkish");
    let _: petname::lang::luxembourgish::Petnames<'static> =
        petname::luxembourgish!("words/luxembourgish");
}
