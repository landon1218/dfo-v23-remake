// A bone thrown up (30417). `[int data]`: how wide and deep the ground is on which others then fall (30418). How many
// fall, from how high and that they come one after the other is a guess.
fn start(me) { me.gravity(0); me.move_at(0, 0, 700); me.last(600); }
fn over(me) {
    let wide = me.number(0) / 2;
    let deep = me.number(1) / 2;
    for n in 0..12 { me.make(30418, me.random(-wide, wide), me.random(-deep, deep), 0, #{ after: 200 + n * 90, height: 420 }); }
    me.done();
}
