pub fn constructor() -> fuel_telemetry::Result<fuel_telemetry::WorkerGuard> {
    let (_layer, guard) = fuel_telemetry::new!()?;
    Ok(guard)
}

pub fn with_watchers() -> fuel_telemetry::Result<fuel_telemetry::WorkerGuard> {
    let (_layer, guard) = fuel_telemetry::new_with_watchers!()?;
    Ok(guard)
}
