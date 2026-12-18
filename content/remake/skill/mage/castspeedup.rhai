// Memorize: faster casting; `full_charge` in common.rhai shortens the gathering. Columns: 0 faster casting, 1 less
// gathering, both in 0.1%. Source: client 006e6700.
fn passive(me) { me.gift(#{ cast_speed: me.info(0) }); }
