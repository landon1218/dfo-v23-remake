// Where rocks fall (1028). `[int data]`: so many percent every three seconds while somebody is there. That one of each size
// comes down is a guess.
fn start(me) { me.disarm(); }

fn tick(me) {
    if !me.every(this.soon(me, 3000)) || me.foes(68, 70, 50).is_empty() || !me.chance(me.number(0)) { return; }
    me.shake(3, 500);
    for n in 0..8 { me.make(1029, me.random(-68, 70), me.random(-50, 50), 500, #{ n: n, after: n * 80 }); }
}
fn over(me) { }
