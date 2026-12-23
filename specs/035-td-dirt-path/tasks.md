# Spec 035 tasks — dirt path

**Removed.** The raid path was built and later retired with the capital system.
Boxes show what exists in the code today; see [spec.md](spec.md).

- [x] T1 core: `hex_line` in `crates/idlecore-core/src/grid.rs` still exists with
  its tests, but nothing else calls it
- [ ] T2 server: spawn point stamped at capital placement (removed; the
  `spawn_q` / `spawn_r` columns remain unused)
- [ ] T3 server: raid march along the path and single wave spawn point (removed)
- [ ] T4 client: dirt overlay and spawn pad (removed)
- [ ] T5 verification of the raid path (no longer applies)
- [ ] T6 capital contact rule, shorter spawn distance, smooth ribbon (removed)
- [ ] T7 random curved path (removed; the `path_hexes` column remains unused)
