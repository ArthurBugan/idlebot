use super::*;

pub(super) fn register_net_callbacks(
    conn: &DbConnection,
    tx: Sender<NetEvent>,
    dirty: std::sync::Arc<std::sync::atomic::AtomicU64>,
    td_dirty: std::sync::Arc<std::sync::atomic::AtomicU64>,
) {
    conn.db.player().on_insert({
        let dirty = dirty.clone();
        move |_ctx, _row| {
            dirty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    });
    conn.db.player().on_delete({
        let dirty = dirty.clone();
        move |_ctx, _row| {
            dirty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    });
    conn.db.player().on_update({
        let dirty = dirty.clone();
        move |_ctx, _old, _new| {
            dirty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    });

    macro_rules! td_bump {
        ($table:ident) => {{
            let dirty = td_dirty.clone();
            conn.db.$table().on_insert(move |_ctx, _row| {
                dirty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
            let dirty = td_dirty.clone();
            conn.db.$table().on_update(move |_ctx, _old, _new| {
                dirty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
            let dirty = td_dirty.clone();
            conn.db.$table().on_delete(move |_ctx, _row| {
                dirty.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
        }};
    }
    td_bump!(capital);
    td_bump!(territory);
    td_bump!(defense_structure);
    td_bump!(mob);
    td_bump!(raid_wave);
    td_bump!(combat_event);

    conn.subscription_builder()
        .on_error({
            let tx = tx.clone();
            move |_ctx, err| {
                let _ = tx.send(NetEvent::ConnectError(format!("subscription: {err}")));
            }
        })
        .subscribe(crate::net::region::GLOBAL_QUERIES);
}
