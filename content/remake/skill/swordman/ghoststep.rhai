// Ghost Step: he is quicker, a ghost at his shoulder. When he runs he fades from sight for a while, and nothing touches
// him until he can be seen again; to do so once more he has to stop first.
// Columns: 0 how long it lasts, 1 how long he is gone, 2 speed. Fixed: 0 rest after, 1 how long he must run first.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("SM_GHOSTSTEP"); }
    me.linger(me.info(0));
}

fn over(me) { this.after_spell(me); }

fn buff_start(me) {
    me.boost("ghost step", me.info(0), #{ move_speed: me.info(2) });
    this.ran = 0;
    this.gone = 0;
    for n in 1..=2 { me.effect("ghoststep/appear" + n, n - 3); }
}

fn ghost(me, on) {
    for n in 1..=2 { if on { me.wear("ghoststep/stay" + n, n - 3); } else { me.drop("ghoststep/stay" + n); } }
}

fn buff_tick(me) {
    if me.after(540) { ghost(me, true); }
    if this.gone > 0 {
        this.gone -= 1000 / 60;
        if this.gone <= 0 {
            me.drop("ghoststep/ghost3");
            me.effect("ghoststep/ghostend", 2);
            me.sound("GHOSTSTEP_APPEAR");
        }
        return;
    }
    if !me.doing("run") { this.ran = 0; return; }
    this.ran += 1000 / 60;
    if this.ran >= me.fixed(1) && this.ran < 1000000 {
        this.ran = 1000000;
        this.gone = me.info(1);
        me.invincible(me.info(1));
        me.boost("ghost gone", me.info(1), #{});
        me.tint([255, 255, 255, 60], 80, me.info(1));
        me.wear("ghoststep/ghost3", 1);
        me.sound("GHOSTSTEP_DISAPPEAR");
    }
}

fn buff_end(me) {
    me.unboost("ghost step");
    ghost(me, false);
    me.drop("ghoststep/ghost3");
    for n in 1..=2 { me.effect("ghoststep/disappear" + n, n - 3); }
}
