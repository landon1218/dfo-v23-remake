// Load Revolver: increases Revolver reload speed by 20%.
fn passive(me) {
    if me.weapon != 0 { return; }
    me.gift(#{ gun_reload: me.info(0) });
}
