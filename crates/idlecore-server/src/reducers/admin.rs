use super::*;

#[reducer]
pub fn spawn_bots(ctx: &ReducerContext, count: u32) -> Result<(), String> {
    let address = crate::jobs::admin(ctx)?;
    crate::bots::spawn_near(ctx, &address, count)
}

#[reducer]
pub fn remove_bots(ctx: &ReducerContext) -> Result<(), String> {
    crate::jobs::admin(ctx)?;
    crate::bots::remove_all(ctx);
    Ok(())
}

#[reducer]
pub fn run_job(ctx: &ReducerContext, job: String) -> Result<(), String> {
    use idlecore_core::jobs as jb;
    crate::jobs::admin(ctx)?;
    match job.as_str() {
        jb::UPKEEP => crate::scheduler::eco_maintenance_tick(ctx),
        jb::IDLE => crate::scheduler::idle_gains_tick(ctx),
        jb::RAIN => crate::scheduler::rain_tick(ctx),
        _ => return Err(nt::JOB_UNKNOWN.with(&[&job])),
    }
    Ok(())
}
