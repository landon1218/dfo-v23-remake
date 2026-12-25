// Hurricane 'n' Roll: hooks right and left over and over, drawing the enemies about him in, then uppercuts that throw
// them away. Holding the key keeps him rolling, up to so many times. Columns: 0 a hook's percent, 1 the uppercut's,
// 2 most rolls (two hooks each), 3 how far it draws in, 4 and 5 how fast across and in depth. Fixed: 0 speed forward,
// 1 the highest an enemy can be drawn from. Code: 00712390 and 0070d7d0 state 0x25 (0 hooks, 1 uppercut);
// "hrl attraction pos" in data/skill/priest.sd.
fn ready(me) { this.planted(me) }

fn start(me) {
    if me.stage == 0 {
        this.rolls = 0;
        me.play("etc", 26);
        me.sound("PR_HROLL");
        me.strike(24);
        me.percent(me.info(0));
        me.move_at(me.fixed(0), 0, 0);
        me.effect("hurricaneroll/hookstart", 1);
        me.effect("hurricaneroll/area1", 5);
        me.effect("hurricaneroll/area2", -5);
        me.sound("HR_HURRICANE_LOOP");
        me.sound("R_HR_ATK");
        this.second = false;
        this.rolls = 1;
        return;
    }
    me.stop();
    me.play("etc", 27);
    me.sound("PR_HROLL_FIN");
    me.strike(25);
    me.percent(me.info(1));
    me.effect("hurricaneroll/upper", 1);
    this.last = false;
}

fn tick(me) {
    if me.stage != 0 { return; }
    // Those near are drawn to a spot before him.
    let at = me.tuned("hrl attraction pos");
    let wide = me.info(3) / 2;
    for foe in me.foes(wide, wide, wide) {
        if foe.z > me.fixed(1) { continue; }
        let ms = 1000 * max(abs(foe.x - (me.x + at * me.ahead)) / max(1, me.info(4)), abs(foe.y - me.y) / max(1, me.info(5)));
        me.pull(foe, (me.x + at * me.ahead - foe.x) * me.ahead, me.y - foe.y, max(16, ms));
    }
}

fn frame(me, n) {
    if me.stage == 0 && !this.second && n > 6 {
        this.second = true;
        me.again();
        me.sound("R_HR_ATK");
    }
    if me.stage == 1 && !this.last && n > 1 {
        this.last = true;
        me.sound("HR_LAST_ATK");
    }
}

fn over(me) {
    if me.stage == 1 { return me.done(); }
    if this.rolls < me.info(2) && me.holds("skill") {
        this.rolls += 1;
        this.second = false;
        me.again();
        me.set_frame(0);
        me.effect("hurricaneroll/hookloop", 1);
        me.sound("R_HR_ATK");
        return;
    }
    me.enter(1);
}
