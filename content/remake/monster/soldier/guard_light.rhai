// The Guard of Light (50068). Attack 2 calls lightning down on everyone (30311) once its casting is done. The rest of its
// `[int data]` is about minions that it calls below 80, 60 and 40 percent of its health; which ones is not recovered.
fn buff_tick(me) {
    this.begins(me);
    if me.attack_number != 2 { return; }
    if this.at(me, 0) { me.wear(5, 1); }
    if !this.at(me, 1) { return; }
    me.drop(5);
    me.flash([50, 100, 500, 60, 0, 0, 40]);
    for foe in me.foes_round(2000) { me.make(30311, (foe.x - me.x) * me.ahead, foe.y - me.y, 0); }
}
