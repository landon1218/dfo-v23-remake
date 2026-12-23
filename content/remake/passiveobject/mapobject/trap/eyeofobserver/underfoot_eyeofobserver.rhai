// The Observer's Eye (1051). `[int data]`: how much it withstands, how far it sees, how often it looks, and a level. That what
// it sees is cursed at that level is a guess.
fn start(me) {
    if me.stage == 0 {
        if this.known != true { this.known = true; me.toughen(me.number(0)); }
        me.play("stand");
    } else {
        me.play("etc", 0);
    }
}

fn seen(me) { me.foes(me.number(1), me.number(1), me.number(2)).filter(|f| f.is_player) }

fn tick(me) {
    if me.stage == 0 && me.every(this.soon(me, me.number(3))) && !this.seen(me).is_empty() { me.enter(1); }
}

fn over(me) {
    if me.stage == 0 { me.play("stand"); return; }
    for f in this.seen(me) { if !f.suffers("curse") { me.suffer(f, "curse", me.number(4)); } }
    me.enter(0);
}
