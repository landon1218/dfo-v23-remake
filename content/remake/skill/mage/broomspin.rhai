// Broomstick Spin: dives spinning on a broomstick, landing rapid multi-hits and crashing into a shockwave (23040).
// Columns: 0 spin %, 1 crash shockwave power. Fixed: 0 max spin ms (1000), 1 base hit gap (200), 6 descend speed (350).
// Mage etc motions 34 (ready), 35 (spin), 36 (delay), 37 (tumble); etc attack 26.
const USE = ["air", "again"];

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 34);
        me.stop();
        if !me.in_air { me.leap(260); }
        return;
    }
    if me.stage == 1 {
        me.play("etc", 35);
        me.strike(26);
        me.percent(me.info(0));
        if me.level_of("friendlyfluorescent") > 0 {
            me.status("lightning", [
                me.info_of("friendlyfluorescent", 4) / 10,
                me.info_of("friendlyfluorescent", 5),
                me.info_of("friendlyfluorescent", 6),
                me.info_of("friendlyfluorescent", 7),
            ]);
        }
        me.move_at(240, 0, -260);
        me.last(me.fixed(0));
        this.gap = me.fixed(1);
        return;
    }
    me.stop();
    me.disarm();
    me.play("etc", 37);
    me.make(23040, 20, 0, 0, #{ power: me.info(1) });
    me.shake(7, 250);
}

fn tick(me) {
    if me.stage != 1 { return; }
    if me.pressed("skill") || me.pressed("attack") { this.gap = max(me.fixed(2), this.gap - 25); }
    if me.every(this.gap) { me.again(); }
}

fn land(me) {
    if me.stage == 1 { me.enter(2); }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); }
    else if me.stage == 1 { me.enter(2); }
    else { me.done(); }
}
