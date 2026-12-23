// Progue (50004): stones (30076) from afar, bombs (30023), and mines (30043) where he sits down.
fn buff_tick(me) {
    this.begins(me);
    switch me.attack_number {
        0 => if this.at(me, 2) { me.fling("monster/goblin/particle/fastthrowstone.ptl", 30076, 20, 0, 60); },
        3 => if this.at(me, 2) { me.fling("monster/goblin/particle/aimingbomb.ptl", 30023, 20, 0, 60); },
        4 => if this.at(me, 0) { me.make(30043, 0, -1, 0); },
        _ => {}
    }
}
