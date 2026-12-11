// These constants witness assembly string generation without assembling ARM code.
pub const READ: &str = bracer::a32_read_spsr_to!("{temp}");
pub const WRITE: &str = bracer::a32_write_spsr_from!("r0");
pub const BRANCH: &str = bracer::a32_fake_blx!("r12");
pub const SECTION: &str = bracer::put_fn_in_section!(".text.example");
pub const CONTROL: &str =
    bracer::a32_set_cpu_control!(Supervisor, irq_masked = true, fiq_masked = false);
pub const ADOPTED_CONTROL: &str =
    bracer::a32_set_cpu_control!(System, irq_masked = true, fiq_masked = true);
pub const SCOPE: &str = bracer::t32_with_a32_scope!("nop", bracer::a32_read_spsr_to!("r0"));
pub const CHECK: &str = bracer::when!(("r0" >=u "r1")[4]{ "nop", });
