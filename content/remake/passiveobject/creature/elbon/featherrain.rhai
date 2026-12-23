// Feather Rain: `[int data]` has its time, when it first strikes, how often it does and how far it reaches. The
// feathers come down as `particle/featherrain.ptl` says.
fn start(me) {
    me.last(3000);
}

fn tick(me) {
    if me.after(100) { this.falling = true; this.left = 4; }
    if this.falling == true && this.left > 0 && (this.left == 4 || me.every(725)) {
        this.left -= 1;
        me.again();
        for foe in me.foes_round(300) { me.hit(foe); }
    }
    if me.every(83) { me.make(60016, me.random(-290, 10), me.random(-150, 150), 450); }
}

fn over(me) { me.done(); }
