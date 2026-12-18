// Snow Dust (Chilling Powder): enchants the broomstick with ice damage and a chance to freeze on hit.
// Columns: 0 duration ms, 1-8 bonus magic damage, 10-12 freeze (chance 0.1%, lv, ms). Befriend Jack Frost extends duration.
fn start(me) {
    if !this.cast(me, 2, 1, 0, 0, 250) { return; }
    let ms = me.info(0);
    if me.level_of("friendlyjackfrost") > 0 { ms += me.info_of("friendlyjackfrost", 3); }
    me.linger(ms);
}

fn buff_hit(me, foe) {
    if me.doing("attack") || me.doing("dash attack") || me.doing("jump attack") {
        me.wound(foe, me.info(1));
        me.afflict(foe, "freeze", [me.info(10) / 10, me.info(11), me.info(12)]);
    }
}

fn over(me) { this.after_cast(me); }
