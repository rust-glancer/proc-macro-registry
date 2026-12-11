#[cfg(test)]
use trdelnik_client::FutureExt;

#[turdle_test::trdelnik_test(root = ".")]
async fn smoke() {
    assert_eq!(Some(4), [4].first().copied());
}
