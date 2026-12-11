use fbinit::FacebookInit;

#[fbinit::main(disable_fatal_signals = sigterm_only)]
fn main(fb: FacebookInit) {
    consume(fb);
}

#[fbinit::test(disable_fatal_signals = none)]
async fn example(fb: FacebookInit) {
    consume(fb);
}

fn consume(_: FacebookInit) {}
