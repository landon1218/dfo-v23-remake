// Pan Revolver: reduces Revolver firing delay and increases piercing.
// Columns: 0 delay reduction %, 1 piercing+.
fn passive(me) {
    if me.weapon != 0 { return; }
    me.gift(#{ gun_delay: me.info(0), gun_piercing: me.info(1) });
}
