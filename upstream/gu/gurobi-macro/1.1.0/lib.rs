pub fn make(model: &mut gurobi_rs::Model) -> gurobi_rs::Result<()> {
    let x = gurobi_rs::add_var!(model, gurobi_rs::VarType::Continuous, name: "x")?;
    model.add_constr("bound", gurobi_rs::c!(x >= 2.0))?;
    Ok(())
}
