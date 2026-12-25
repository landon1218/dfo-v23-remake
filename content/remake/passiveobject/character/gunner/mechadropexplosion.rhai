// A Land Runner of Mech Drop (22227) as it falls, and its burst. One of a rare kind (`robot`) gets up instead.
fn start(me) {
    if this.falls == () { return this.goes_off(me); }
    me.disarm();
    let kind = ["rx78_ani", "firerx78_ani", "headingrx78_ani", "healrx78_ani", "healrx78_ani"][max(0, this.robot - 60013)];
    this.look = "monster/gunner/robot/" + kind + "/drop";
    me.wear(this.look, 1);
    me.wear(this.look + "effect", 1);
    me.move_at(this.falls[0], 0, this.falls[1]);
    me.gravity(0);
    me.last(4000);
}

fn land(me) {
    if this.falls == () || this.down == true { return; }
    this.down = true;
    me.move_at(0, 0, 0);
    me.drop(this.look);
    me.drop(this.look + "effect");
    let m = me.master;
    if this.robot > 0 && m != () {
        m.summon(this.robot, this.lv, (me.x - m.x) * m.ahead, me.y - m.y, 0);
        return me.done();
    }
    me.strike(0);
    me.percent(this.percent);
    me.size(this.size);
    this.goes_off(me);
}

fn goes_off(me) {
    me.play("waiting");
    this.fireworks(me, "none");
    me.burst("monster/gunner/robot/particle/rx78_boom.ptl", 0, 0, 20);
    me.sound("R_BOMB");
    me.last(me.age + 300);
}

fn over(me) { me.done(); }
