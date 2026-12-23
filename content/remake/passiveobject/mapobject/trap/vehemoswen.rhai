// A lump of the Behemoth's (1071) swells when struck. `[int data]`: after how many blows, how long until it goes down again if
// left alone, and how fast after the Behemoth has jerked, which changes gravity (`lift`) for everyone.
fn start(me) { this.endure(me); this.size = 0; this.blows = 0; this.calm = 0.0; }

fn look(me) { if this.size == 0 { me.play("stand"); } else { me.play("etc", this.size - 1); } }

fn hurt(me, foe, amount) {
    this.endure(me);
    if this.jerked == true { return; }
    this.calm = 0.0;
    this.blows += 1;
    me.play("etc", 2 + this.size);
    if this.blows < me.number(0) { return; }
    this.blows = 0;
    if this.size < 2 { this.size += 1; return; }
    this.jerked = true;
    me.shake(8, 1000);
    for f in me.foes(5000, 5000, 5000) { this.lift(me, f, 3); }
}

fn tick(me) {
    if this.size == 0 { this.jerked = false; return; }
    this.calm += 1000.0 / 60;
    if this.calm < me.number(if this.jerked == true { 2 } else { 1 }) { return; }
    this.calm = 0.0;
    this.size -= 1;
    this.look(me);
}

fn over(me) { this.look(me); }
