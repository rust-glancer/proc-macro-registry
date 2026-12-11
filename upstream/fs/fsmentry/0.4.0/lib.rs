fsmentry::fsmentry! {
    pub enum Mode { Waiting -finish-> Finished(u32) }
}

pub fn finish(mode: &mut Mode, value: u32) {
    if let ModeEntry::Waiting(entry) = mode.entry() {
        entry.finish(value);
    }
}
