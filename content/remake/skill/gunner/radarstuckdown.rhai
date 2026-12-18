// Spectral Search Eye: passively lowers evasion of enemies lined up ahead of the Launcher (effectively boosting hit rate).
// Columns: 0 hit rate bonus (0.1%).
fn passive(me) {
    me.gift(#{ hit_rate: me.info(0) / 10 });
}
