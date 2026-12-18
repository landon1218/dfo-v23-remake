// Secret / Backup Land Runner: when struck, has a chance to automatically drop an RX-78 Land Runner (60002).
// Columns: 0 trigger chance %, 1 double-spawn chance (0.1%).
fn buff_hurt(me, foe, amount) {
    if me.chance(me.info(0)) {
        let lv = if me.level_of("robotrx78") > 0 { me.info_of("robotrx78", 0) } else { me.char_level };
        me.summon(60002, lv, 15, 0, 7000);
    }
}
