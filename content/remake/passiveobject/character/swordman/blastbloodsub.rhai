fn start(me) { this.every = (me.ms_until(4) - me.ms_until(1)) / this.hits; }
fn tick(me) { if me.every(this.every) { me.again(); } }

fn hit(me, foe) {
    if foe.z > 1 { return; }
    foe.scene("passiveobject/character/swordman/animation/blastbloodhit1", 0, 1, 0);
    foe.scene("passiveobject/character/swordman/animation/blastbloodhit2", 0, 2, 0);
}
