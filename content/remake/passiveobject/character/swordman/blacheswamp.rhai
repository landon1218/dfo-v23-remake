fn start(me) {
    me.play("etc", 0);
    me.sound("S_SWAMP_CREATION");
    me.pour("blachesmoke", 0, 0, 0);
    // The ghosts it eats.
    for place in this.eaten {
        me.dart(#{
            head: "character/swordman/effect/animation/blache/ballhead", tail: "character/swordman/effect/animation/blache/balltail",
            from: place, up: 0, ms: 700, bow: 80,
        });
    }
    this.next = me.tuned("blc shake start rate") / 100;
}

fn tick(me) {
    if me.every(250) {
        for foe in me.foes_round(this.reach) {
            let share = this.shares[foe.rank];
            foe.boost("blache", 500, #{ move_speed: -this.slow * share, hit_rate: -this.miss * share });
        }
    }
    if me.every(140) { me.scene("blache/bubble" + (1 + me.pick(2)), me.random(-150, 150), me.random(-35, 35), 0); }
    let part = me.age / this.ms;
    if part > this.next && me.every(200) {
        me.shake(lerp(me.tuned("blc init shake degree"), me.tuned("blc final shake degree"), part - this.next, 1 - this.next), 200);
    }
    if me.age >= this.ms {
        me.scene("blache/swampsplash", 0, 2, 0);
        me.burst("passiveobject/character/swordman/particle/blachesplash.ptl", 0, 0, 0);
        me.make(20054, 0, 1, 0, this);
        me.done();
    }
}

fn over(me) { me.pause(); }
