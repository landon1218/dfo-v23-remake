// Lightning Strike: a mark that the direction keys move; each press of the attack or skill key sends a bolt there, and
// one falls by itself if she waits too long. The jump key ends it. Columns: 0 bolts, 1 bolts when fully gathered, 2-3
// percent plain and full, 4-6 stun when fully gathered: chance in 0.1%, level, ms. Fixed: 0 rest after, 1 time to
// gather fully, 2 time between bolts, 3 how far ahead the mark begins, 4 how far it goes, 5-6 how fast, 7 how soon a
// bolt falls (100 is a second), 8 the longest wait for one. Source: state 0xa of the Mage's skill code, skill 0x37.
fn start(me) {
    if me.stage == 0 {
        this.cast(me, 3, 3, me.fixed(1), 0, 0);
        me.effect("thunderstrikecast", 1);
        return;
    }
    if me.stage == 1 {
        this.cast(me, 3, 3, 0, 0, 600000);
        this.bolts = me.info(if this.charge >= 1000 { 1 } else { 0 });
        this.waited = 0.0;
        this.next = 0.0;
        this.eb_mark(me, 3);
        this.mark(me, me.fixed(3), me.fixed(5), me.fixed(6), me.fixed(4));
        me.wear("thunderstrikearea", -1, 0, 0, me.fixed(4) * 0.0033112583);
        me.sound("THUNDERC_MCIRCLE");
        me.sound("WZ_THUNDERC_01");
        this.cool_spell(me, "thunderstrike");
        return;
    }
    me.last(me.fixed(0));
}

fn bolt(me) {
    this.look(me);
    let stun = if this.charge >= 1000 { [me.info(4) / 10, me.info(5), me.info(6)] } else { () };
    me.make(23020, this.mark_ahead, this.mark_deep, 0, #{
        percent: this.mastered(me, "thunderstrike", 3, this.by_charge(me, 2, 3)), stun: stun,
        after: 100000 / me.fixed(7),
    });
    me.effect("thunderstrikeblast", 1);
    me.sound("SG_KNOCK");
    me.sound("WZ_THUNDERC_02");
    this.bolts -= 1;
    this.waited = 0.0;
    this.next = me.fixed(2);
}

fn tick(me) {
    this.gather(me);
    if me.stage != 1 { return; }
    this.waited += 1000.0 / 60;
    this.next -= 1000.0 / 60;
    if me.pressed("jump") { return me.enter(2); }
    let wanted = me.pressed("attack") || me.pressed("skill") || this.waited >= me.fixed(8);
    if !wanted || this.next > 0 { return; }
    this.bolt(me);
    if this.bolts <= 0 { me.enter(2); }
}

fn over(me) { this.after_cast(me); }

fn leave(me) {
    this.unmark(me);
    me.drop("thunderstrikearea");
}
