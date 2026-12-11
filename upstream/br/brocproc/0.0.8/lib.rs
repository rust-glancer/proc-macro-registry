pub fn print_progress(value: u32) {
    brocproc::xprint!("starting");
    brocproc::xprintln!(value);
    brocproc::xeprintln!(value);
    brocproc::xprintb!("progress", value);
}
