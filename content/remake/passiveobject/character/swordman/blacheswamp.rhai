fn start(me) {
    me.play("etc", 0);
    this.next = me.tuned("blc shake start rate") / 100;
}

fn tick(me) {
    if me.every(250) {
        for foe in me.foes_round(this.reach) {
            let share = this.shares[foe.rank];
            foe.boost("blache", 500, #{ move_speed: -this.slow * share, hit_rate: -this.miss * share });
        }
    }
    let part = me.age / this.ms;
    if part > this.next && me.every(200) {
        me.shake(lerp(me.tuned("blc init shake degree"), me.tuned("blc final shake degree"), part - this.next, 1 - this.next), 200);
    }
    if me.age >= this.ms {
        me.make(20054, 0, 1, 0, this);
        me.done();
    }
}

fn over(me) { me.pause(); }
