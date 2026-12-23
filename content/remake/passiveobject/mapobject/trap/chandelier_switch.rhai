// The switch of the chandeliers (889). `[int data]`: it changes after so many blows or one so hard; in the dark players miss
// more often, in tenths of a percent.
fn start(me) { this.endure(me); this.blows = 0; this.lit = false; }

fn hurt(me, foe, amount) {
    this.endure(me);
    this.blows += 1;
    if this.blows < me.number(0) && amount < me.number(2) { return; }
    this.blows = 0;
    this.lit = !this.lit;
    me.play("etc", if this.lit { 1 } else { 0 });
    for c in me.things(890) { c.remember("lit", if this.lit { 1 } else { 0 }); }
}

fn tick(me) {
    if this.lit || !me.every(500) { return; }
    for f in me.foes(5000, 5000, 5000) { if f.is_player { f.boost("darkness", 700, #{ stuck: me.number(1) / 10.0 }); } }
}

fn over(me) { }
