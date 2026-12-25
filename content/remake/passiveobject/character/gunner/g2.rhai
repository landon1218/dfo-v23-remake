// One of the three of G-2 Rolling Thunder (22250), which circle him. `[etc motion]`: 0 and 1 while it charges, 2 and 3
// charged, with a box, 4 the spark with its lights 5, 8 and 9, 6 and 7 how it comes and goes.
fn start(me) {
    if me.stage == 0 { me.effect(6, 1); me.sound("G2_CHARGE"); }
    for n in [1, 3] { me.drop(n); }
    if me.stage == 0 {
        me.play("etc", 0);
        me.wear(1, 1);
        me.disarm();
        me.last(this.charge);
    } else if me.stage == 1 {
        me.play("etc", 2);
        me.wear(3, 1);
        me.strike("passiveobject/character/gunner/attackinfo/g2body.atk");
        me.percent(this.part);
        me.remember("charged", 1);
        me.sound("G2_LOOP");
        me.last(this.life);
    } else {
        me.remember("charged", 0);
        me.play("etc", 4);
        me.strike(0);
        me.percent(this.blast);
        for n in [5, 8, 9] { me.effect(n, 1); }
        me.shake(4, 150);
    }
}

fn tick(me) {
    this.lived = (this.lived ?? 0.0) + 1000.0 / 60;
    me.remember("left", this.life - this.lived);
    let m = me.master;
    if m == () || !m.alive || this.lived >= this.life { return me.done(); }
    let turn = (this.phase + this.lived * 360 / this.round) * PI() / 180;
    me.shift_to(m.x + this.wide / 2.0 * turn.cos(), m.y + this.wide / 5.0 * turn.sin());
    me.set_height(m.z + 65);
    me.face(m.left);
    if me.stage != 1 { return; }
    // The time for one round is the time between two blows.
    if me.every(this.round) { me.again(); }
    if me.recall("fire") > 0 {
        me.remember("fire", 0);
        me.enter(2);
    }
}

fn over(me) { me.enter(if me.stage == 0 { 1 } else { 0 }); }
