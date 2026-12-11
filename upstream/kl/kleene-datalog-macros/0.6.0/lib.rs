use kleene_datalog::{DatalogError, Program, Rel, datalog};

pub fn new_program() -> Result<(Program, Rel<2>), DatalogError> {
    let (program, rels) = datalog! {
        input edge/2 as "edge table" .
        derived reach/2 .
        counted totals/2 .
    }?;
    Ok((program, rels.reach))
}
