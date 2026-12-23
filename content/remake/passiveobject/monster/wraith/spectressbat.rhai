// The Lady Specter's swarm of bats (30300). `[int data]`: how likely it blinds. How fast and how far it flies is a guess.
fn start(me) { me.move_at(320, 0, 0); me.last(1200); }
fn tick(me) {
    if me.frame >= me.frames - 1 { me.set_frame(0); }
    if me.every(100) { me.burst("passiveobject/monster/wraith/particle/flybat.ptl", 0, 0, 30); }
}
fn hit(me, foe) { me.afflict(foe, "blind", [me.number(0), me.char_level, 5000]); }
fn over(me) { me.set_frame(0); }
