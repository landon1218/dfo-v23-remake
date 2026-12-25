// A missile of a Tempester (22225): it falls back, then speeds after its target, and bursts at whom it touches or on the
// ground. `[etc motion]`: 0 and 1 are the burst in the air, 2 and 3 the one on the ground, 4 is hers.
fn start(me) {
    if this.hers == true { me.play("etc", 4); }
    me.last(2000);
    this.smoke = 0;
}

fn tick(me) {
    if this.burst == true { return; }
    // `tempestermissile.ptl`: from -400 to 800 ahead within half a second.
    let ahead = -400 + 1200 * min(1.0, me.age / 500);
    let foe = this.target;
    if foe == () || !foe.alive { return me.move_at(ahead, 0, -120); }
    let left = max(60.0, abs(foe.x - me.x));
    let quick = max(200.0, abs(ahead));
    let side = if me.age < 300 { this.side * 60 } else { 0 };
    me.move_at(ahead, (foe.y - me.y) * quick / left + side, if me.age < 300 { 40 } else { (foe.z + foe.height / 2 - me.z) * quick / left });
    if me.every(50) {
        this.smoke += 1;
        me.scene("passiveobject/character/gunner/animation/tempester/missilesmoke" + (1 + this.smoke % 3), -8, 0, 0);
    }
}

fn bursts(me) {
    if this.burst == true { return; }
    this.burst = true;
    me.move_at(0, 0, 0);
    let low = if me.z < 15 { 2 } else { 0 };
    me.play("etc", low);
    me.effect(low + 1, -1);
    me.strike(0);
    if this.blast != () { me.power(this.blast); }
}

fn hit(me, foe) { this.bursts(me); }
fn land(me) { this.bursts(me); }
fn over(me) { if this.burst == true { me.done(); } else { this.bursts(me); } }
