pub fn add_variables(model: &mut grb::Model) -> grb::Result<()> {
    let continuous = grb::add_ctsvar!(model, bounds: 0..3)?;
    let binary = grb::add_binvar!(model)?;
    let integer = grb::add_intvar!(model)?;
    let other = grb::add_var!(model, grb::VarType::Continuous, name: "other")?;
    model.add_constr("maximum", grb::c!((continuous + other) <= 4))?;
    model.add_range("interval", grb::c!((binary + integer) in 0..3))?;
    Ok(())
}
