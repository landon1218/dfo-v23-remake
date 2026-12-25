// The bomb of Quantum Bomb (22206). `[int data]`: how it falls (-100, -1500; 100, 1500 is its other direction), 4 how wide its
// burst is as drawn, 5 to 8 how it shakes the picture. `[etc motion]` 0 to 4 are the burst.
fn start(me) {
    me.sound("BOMB_DROP");
    me.move_at(1060, 0, -1060);
    me.gravity(0);
    this.tail = 0;
}

fn tick(me) {
    if this.burst == true || !me.every(33) { return; }
    this.tail += 1;
    me.scene("passiveobject/character/gunner/animation/dropbombtail" + (1 + this.tail % 3), -60, -1, 60);
}

fn land(me) {
    if this.burst == true { return; }
    this.burst = true;
    me.move_at(0, 0, 0);
    me.play("etc", 1);
    me.strike(0);
    me.power(this.blast_power);
    me.status("lightning", this.lightning);
    me.size(this.wide * 100 / max(1, me.number(4)));
    me.effect(2, -1);
    me.effect(0, 1);
    me.effect(3, -1);
    me.effect(4, -1);
    me.burst("passiveobject/character/gunner/particle/dropbomblightdestroy.ptl", 0, 0, 0);
    me.sound("BOMB_EXPLOSION");
    me.shake(me.number(5), me.number(6));
    me.shake(me.number(7), me.number(8));
    me.flash([60, 100, 260, 60, 255, 255, 220]);
}

fn over(me) { if this.burst == true { me.done(); } }
