// G-1 Corona drone (22247): hovers near the Mechanic and fires plasma shots (22248) ahead.
fn start(me) { me.last(this.life); }

fn tick(me) {
    if me.master != () {
        me.shift_to(me.master.x - me.master.ahead * 25, me.master.y);
        me.face(me.master.left);
    }
    if me.every(this.gap) {
        me.make(22248, 25, 0, 0, #{ percent: this.percent });
    }
}

fn over(me) { me.done(); }
