// Steyr AMR shell (22203): it sticks in whom it hits, and goes off after a while (22218, hers 22262).
fn start(me) {
    // As fast and for as long as `steyr.ptl` says, and turned towards whoever it was aimed at.
    me.move_at(800, 800 * this.aside, 0);
    me.last(1000);
    let foe = this.beside_barrel(me, this.near, false);
    if foe != () { me.shift_to(foe.x, foe.y); }
}

fn hit(me, foe) {
    if this.stuck != () { return; }
    this.stuck = foe;
    this.off = [foe.x - me.x, foe.y - me.y];
    me.move_at(0, 0, 0);
    me.disarm();
    me.play("etc", 0);
    me.scene("character/gunner/effect/animation/hiteffect/steyrhit", 0, 0, 0);
    me.last(me.age + this.wait);
}

fn tick(me) {
    if this.stuck == () || !this.stuck.alive { return; }
    me.shift_to(this.stuck.x - this.off[0], this.stuck.y - this.off[1]);
}

fn over(me) {
    if this.stuck != () {
        me.make(this.blast_id, 0, 0, 0, #{ power: this.blast_power, percent: this.blast_pct, size: this.blast_size });
    }
    me.done();
}
