// A victim of Spirazzi's (1011). Called, it runs at whoever is there and bursts (30512) after at most so many ms
// (`[int data]`) near someone; slain before, it leaves its soul (30396). How near is a guess.
fn buff_tick(me) {
    if !me.alive || me.master == () { return; }
    let near = me.target;
    if near == () || abs(near.x - me.x) > 60 || abs(near.y - me.y) > 25 { return; }
    this.lit = (this.lit ?? 0.0) + 1000.0 / 60;
    if this.lit < me.number(0) { return; }
    this.burst = true;
    me.make(30512, 0, 1, 20);
    me.perish();
}
fn buff_end(me) { if this.burst != true && !me.alive { me.make(30396, 0, 1, 0); } }
