// Frost Wing: ice at one enemy after another, every `[int data]` 1 ms within `[int data]` 0. That each is struck once
// and that it takes two seconds at most is our guess.
fn start(me) {
    me.last(2000);
    this.done = [];
}

fn tick(me) {
    if me.every(250) {
        for foe in me.foes_round(300) {
            if foe in this.done { continue; }
            this.done.push(foe);
            me.make(60020, (foe.x - me.x) * me.ahead, foe.y - me.y, 40, #{ foe: foe, dose: this.dose });
            return;
        }
    }
}

fn over(me) { me.done(); }
