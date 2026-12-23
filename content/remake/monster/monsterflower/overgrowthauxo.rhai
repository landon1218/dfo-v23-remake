// The plant Nightshade calls (905). Its third attack looses a poisonous bug (30349), as its `[int data]` says.
fn buff_tick(me) {
    let n = me.attack_number;
    if n != 2 { this.done = 0; return; }
    if me.frame < me.frames / 2 || this.done == 1 { return; }
    this.done = 1;
    let foe = me.target;
    let x = if foe == () { 200 } else { (foe.x - me.x) * me.ahead };
    let y = if foe == () { 0 } else { foe.y - me.y };
    me.make(30349, x, y, 0);
}
