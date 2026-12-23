# Tasks 023: Tower Defense Pivot

> **Removed.** These tasks were delivered and later taken out of the game, so they are listed as removed instead of ticked. See [spec.md](spec.md). The original progress notes are in the git history.

## Original tasks

- **T0.1 to T0.3** Constants, tables and balance tests: removed (some tables remain in the schema)
- **T1.1 to T1.6** Capital and land claim: removed
- **T2.1 to T2.4** Defense structures and build mode: removed
- **T3.1 to T3.3** Raid scheduling and banner: removed
- **T4.1 to T4.6** Raid mobs and tower combat: removed
- **T5.1 to T5.3** End-to-end scenario, regression and README entry: the feature they covered was removed
- **T5.4** `review.md` after a shared playtest: never done, no longer needed

## Retirement

- [x] Compensation rules and their unit tests (`idlecore-core/src/retired.rs`, `idlecore-server/src/retire.rs`)
- [x] Old storage chests converted to house blocks (`adopt_chest` in `idlecore-server/src/housing.rs`)
- [x] Reducers, simulation and Bevy client UI removed
- [ ] Confirm the compensation on the live database
- [ ] Remove unused tables and retirement code (spec.md, D3)
- [ ] Update the README, which still lists this layer as a feature
