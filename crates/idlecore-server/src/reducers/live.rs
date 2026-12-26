use super::*;

#[reducer]
pub fn live_open(ctx: &ReducerContext, host: String, platform: u8) -> Result<(), String> {
    crate::live::open(ctx, &host, platform)
}

#[reducer]
pub fn live_close(ctx: &ReducerContext, platform: u8) -> Result<(), String> {
    crate::live::close(ctx, platform)
}

#[reducer]
pub fn live_join(ctx: &ReducerContext, tiktok_id: String, nickname: String) -> Result<(), String> {
    crate::live::join(ctx, &tiktok_id, &nickname).map(|_| ())
}

#[reducer]
pub fn live_say(ctx: &ReducerContext, tiktok_id: String, nickname: String, text: String) -> Result<(), String> {
    crate::live::say(ctx, &tiktok_id, &nickname, &text)
}

#[reducer]
pub fn live_cheer(ctx: &ReducerContext, tiktok_id: String, nickname: String, kind: u8, amount: u32) -> Result<(), String> {
    crate::live::cheer(ctx, &tiktok_id, &nickname, kind, amount)
}
