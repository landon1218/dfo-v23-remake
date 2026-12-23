// Razor (50008). Attack 1 fires a beam (30027), 3 three blades of stone (30026). That the blades are three is a guess.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n == 1 {
        if this.at(me, 0) { me.effect(0, 1); }
        if this.at(me, 2) { me.make(30027, 60, 1, 90); }
    } else if n == 3 {
        for i in 0..3 { if this.at(me, 3 + i * 2) { me.fling("monster/new_golem/particle/stoneblade.ptl", 30026, 60, (i - 1) * 25, 80); } }
    }
}
