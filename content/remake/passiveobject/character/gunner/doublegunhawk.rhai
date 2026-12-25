// One of the two guns of Death Hawk (22254). It has no picture of its own: which ones it takes from its folder, the third
// throw the largest, is told by their names, and the original's boxes of the same pictures say how far it strikes.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 0);
        this.turn = "doublegunhawk/spin" + (if this.side < 0 { 1 } else { 2 }) + "-" + (this.nth + 1);
        me.wear(this.turn, 1);
        me.wear("doublegunhawk/fire" + (1 + this.nth), 1);
        me.stun(this.stun);
        this.fly(me, this.fast);
        me.last(this.fly_ms);
    } else if me.stage == 1 {
        me.stop();
        me.last(this.hover_ms);
    } else {
        me.remember("back", 1);
        me.last(this.back_ms + 300);
    }
}

fn fly(me, speed) { me.move_at(speed, speed * (this.bend * PI() / 180).tan(), 0); }

fn tick(me) {
    if me.stage == 2 && me.master != () {
        // Back to wherever he is.
        let left = max(50.0, this.back_ms - me.age) / 1000.0;
        me.move_at((me.master.x - me.x) * me.ahead / left, (me.master.y - me.y) / left, 0);
    }
    if !me.every(this.gap) { return; }
    let wide = 50 + this.nth * 10;
    me.again();
    for foe in me.foes(wide, wide, wide / 2) {
        if foe.z < me.z + 50 && foe.z + foe.height > me.z - 80 { me.hit(foe); }
    }
}

fn over(me) { if me.stage < 2 { me.enter(me.stage + 1); } else { me.done(); } }
