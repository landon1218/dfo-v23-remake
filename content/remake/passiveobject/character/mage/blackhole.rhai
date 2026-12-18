// The hole itself (23025): it opens, pulls and strikes, then bursts (client 006534b0, 00653bb0). Its pictures are drawn
// for 364 px across.
fn start(me) {
    me.gravity(0);
    if me.stage == 0 {
        me.play("etc", 0);
        me.within(me.fixed(0));
        me.disarm();
        me.effect(1, 5);
        return;
    }
    if me.stage == 1 {
        me.play("waiting");
        me.size(me.fixed(3) * 0.27472528);
        me.strike("passiveobject/character/mage/attackinfo/blackhole.atk");
        me.percent(this.percent);
        for n in 2..=4 { me.wear(n, n - 1); }
        me.wear(10, -5);
        me.sound("NIGHTH_LOOP");
        me.last(this.stays);
        return;
    }
    for n in 2..=4 { me.drop(n); }
    me.drop(10);
    me.play("etc", 7);
    me.strike(0);
    me.percent(this.blow);
    me.effect(6, -1);
    me.effect(8, 1);
    me.effect(9, 2);
}

fn frame(me, n) {
    if me.stage != 2 || n != 4 { return; }
    me.burst("passiveobject/character/mage/particle/blackholeexp.ptl", 0, 0, 0);
    me.sound("NIGHTH_OUT");
}

fn tick(me) {
    if me.stage != 1 { return; }
    if me.every(me.fixed(2)) { me.again(); }
    for foe in me.foes_round(me.fixed(3) / 2) {
        if foe.z > me.fixed(4) { continue; }
        let dx = (me.x - foe.x) * me.ahead;
        let dy = me.y - foe.y;
        let x = if abs(dx) > 5 { this.pull_x * sign(dx) } else { 0 };
        let y = if abs(dy) > 3 { this.pull_y * sign(dy) } else { 0 };
        me.pull(foe, x, y, 50);
    }
}

fn over(me) { if me.stage < 2 { me.enter(me.stage + 1); } else { me.done(); } }
