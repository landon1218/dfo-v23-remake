// The undead GBL zealot (1038) runs at whom it sees and blows itself up. `[int data]`: the strength of that, how close it
// must be, how much faster it runs (1000 is as fast again), and how near others of its kind go off with it.
fn buff_tick(me) {
    let foe = me.target;
    if foe == () { return; }
    if this.runs != true { this.runs = true; me.boost("charge", 0, #{ move_speed: `${me.number(2) / 10}%` }); }
    if abs(foe.x - me.x) < me.number(1) && abs(foe.y - me.y) < 15 { this.blow_up(me, me.number(3)); }
}
