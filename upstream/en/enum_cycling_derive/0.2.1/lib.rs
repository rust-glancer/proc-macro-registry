use enum_cycling::EnumCycle;

#[derive(EnumCycle)]
pub enum Panel {
    Summary,
    #[skip]
    Hidden,
    Details(u32),
    Search {
        query: String,
    },
}

#[derive(EnumCycle)]
#[cycle(Summary, Search)]
pub enum Menu {
    Search,
    Ignored,
    Summary,
}
