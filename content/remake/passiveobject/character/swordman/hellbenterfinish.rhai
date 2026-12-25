// The burst: draws enemies in, burns them many times, and throws them at the end.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 4);
        for i in 0..=3 { me.effect(i, if i == 0 { -1 } else { i }); }
        return;
    }
    me.play("etc", 6);
    me.wear(5, -1);
    me.wear(7, 1);
    me.strike_as("stand", 0);
    me.power(this.power);
    me.pour("hellbenterloop", 0, 0, 0);
    this.n = 0;
}

fn tick(me) {
    if me.stage == 0 {
        if me.age >= 600 { me.enter(1); }
        return;
    }
    for foe in me.foes_round(this.reach) {
        let dx = foe.x - me.x;
        me.pull(foe, if dx.abs() < 30 { 0 } else if dx * me.ahead > 0 { -90 } else { 90 }, 0, 60);
    }
    if me.every(this.ms / this.hits) {
        this.n += 1;
        me.again();
    }
    if me.age >= this.ms {
        me.strike(0);
        me.power(this.last);
        for foe in me.foes_round(this.reach + 60) { me.hit(foe); }
        me.shake(10, 500);
        me.burst("passiveobject/character/swordman/particle/hellbenterdisappear.ptl", 0, 0, 0);
        for n in 1..=2 { me.scene("passiveobject/character/swordman/animation/hellbenterfinish/disappear" + n, 0, n, 0); }
        me.done();
    }
}

fn over(me) {}
