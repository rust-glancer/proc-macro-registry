bbt_yarn::protocol! {
    pub mod Toggle {
        domain Mode { Off, On }
        state { enabled: bool = false; }
        events { Enable; }
        effects { Changed(active: bool); }
        on Enable {
            case activate when true => {
                set enabled = true;
                emit Changed(enabled);
            }
        }
        #[invariant(id = "BOOL-001", theorem)]
        fn valid() { enabled || !enabled }
    }
}

bbt_yarn::requirements! {
    pub Contract {
        "BOOL-001" => Toggle::valid;
    }
}
