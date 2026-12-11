#[emit::info_span("checking", number)]
pub fn witness(number: u32) -> (u32, String) {
    let path = emit::path!("app::worker");
    let props = emit::props! { count: number, label: "sample" };
    let event = emit::info_evt!(mdl: path, "request", number);
    emit::emit!(evt: event);
    emit::dbg!(number);
    let _metric = emit::sum_metric!(value: number);
    emit::sum_sample!(value: number);
    let (_guard, _frame) = emit::info_span_guard!("processing request", request: number);
    let _template = emit::tpl!("count {count}");
    let text = emit::format!("found {number}");
    (props.count, text)
}
