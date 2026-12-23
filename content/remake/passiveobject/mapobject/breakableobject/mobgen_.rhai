// The machines of Vilmark that call monsters (837, 838). `[int data]` from 7 on: how many of them there may be at once (0: any
// number), which one, where it comes out, and then after how long, how many and of what level, again and again until a 0.
// What follows: -1 it destroys itself, -2 it stops, or the step it goes on from.
const USE = "own pictures";
fn start(me) { this.at = 11; this.since = 0.0; me.wear(0, -1); }

fn tick(me) {
    if this.at < 0 || me.age - this.since < me.number(this.at) { return; }
    let most = me.number(7);
    let kind = me.number(8);
    if most > 0 && me.present(kind) >= most { return; }
    for n in 0..me.number(this.at + 1) { me.summon(kind, me.number(this.at + 2), me.number(9), me.number(10), 0); }
    this.since = me.age;
    this.at += 3;
    if me.number(this.at) != 0 { return; }
    let next = me.number(this.at + 1);
    if next == -1 { me.done(); } else if next == -2 { this.at = -1; } else { this.at = 11 + next * 3; }
}

fn over(me) { }
