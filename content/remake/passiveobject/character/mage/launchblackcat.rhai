// The cat of Pluto (23011) in its five stages: leaves the hand, flies, turns on the ground, flies back, is caught. Each
// has two motions, one over the other. It keeps to the Mage's depth, and strikes a second time once the third picture
// of the turn is past (client 00660ea0, 00661410; times at 00d5d304; flying takes 2 ms a pixel).
fn start(me) {
    let n = me.stage;
    if n == 0 {
        this.x = me.x;
        this.z = me.z;
        this.again = false;
    } else {
        me.drop(n * 2 - 1);
    }
    me.play("etc", n * 2);
    me.wear(n * 2 + 1, 1);
    me.haste(this.faster);
    let flies = this.far * 2;
    this.time = [80.0, flies, 340.0, flies, 80.0][n] / this.faster;
    me.last(this.time);
    this.fly(me);
}

fn fly(me) {
    let part = min(1.0, me.age / this.time);
    let far = this.far;
    let spot = switch me.stage {
        0 => [0.0, 0.0],
        1 => [40 + far * part, -10 * part],
        2 => [far + 135, -this.z],
        3 => [40 + far * (1 - part), -10 * (1 - part)],
        _ => [0.0, 0.0],
    };
    let y = if me.master != () { me.master.y } else { me.y };
    me.shift_to(this.x + spot[0] * me.ahead, y);
    me.set_height(this.z + spot[1]);
}

fn tick(me) {
    this.fly(me);
    if !this.again && (me.stage > 2 || me.stage == 2 && me.frame > 2) {
        this.again = true;
        me.again();
    }
}

fn over(me) { if me.stage < 4 { me.enter(me.stage + 1); } else { me.done(); } }
