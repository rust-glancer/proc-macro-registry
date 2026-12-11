pub use seam::parse;

pub fn parse_args<'a>(
    node: parse::parser::ParseNode<'a>,
    params: &parse::parser::ParseTree<'a>,
) -> Result<(), parse::expander::ExpansionError<'a>> {
    let (_parser, args) = seam_argparse_proc_macro::arguments! {
        [params]
        mandatory(1): literal,
        optional("label"): literal
    }?;
    let _ = args.number.1;
    let _ = args.label;
    Ok(())
}
