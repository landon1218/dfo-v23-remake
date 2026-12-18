// Sparrow Factory building (22255): spawns Sparrow drones (60025) periodically and detonates (22257) when finished.
fn start(me) {
    me.last(this.life);
    this.blown = false;
}

fn tick(me) {
    if me.every(this.gap) {
        let count = if me.master != () { me.master.made(60025).len } else { 0 };
        if count < this.max_n {
            me.summon(60025, this.lv, me.random(-30, 30), me.random(-15, 15), this.life);
        }
    }
}

fn over(me) {
    if !this.blown {
        this.blown = true;
        me.make(22257, 0, 0, 20, #{ percent: this.blast });
        me.shake(9, 300);
    }
    me.done();
}
