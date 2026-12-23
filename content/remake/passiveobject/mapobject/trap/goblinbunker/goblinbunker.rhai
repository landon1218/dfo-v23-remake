// A goblins' bunker (1015). `[int data]` 7 to 10: the least and the most it withstands, and the levels of the icicle and the
// fire that come out of it, beside stones. `[etc motion]`: walls, door, flag and grass, whole and damaged, each also as they are
// struck. How often, how far and at whom they throw is a guess.
const USE = "own pictures";
fn start(me) {
    me.toughen(this.scaled(me, 7, 8));
    this.wall = 2;
    this.dress(me);
}

fn dress(me) {
    for n in 6..19 { me.drop(n); }
    me.play("etc", this.wall);
    let more = if this.wall == 2 { 0 } else { 1 };
    me.wear(18, -1);
    me.wear(7 + more * 3, 1);
    me.wear(12 + more * 2, 2);
    me.wear(16, 3);
}

fn hurt(me, foe, amount) {
    if me.worn > 0 && this.wall == 2 {
        this.wall = 4;
        me.burst("passiveobject/mapobject/trap/goblinbunker/particle/gettodamagemode.ptl", 0, 0, 0);
        this.dress(me);
    }
    me.play("etc", this.wall + 1);
}

fn tick(me) {
    let every = this.soon(me, 3000);
    let prey = me.foes(500, 500, 40).filter(|f| f.is_player);
    if prey.is_empty() { return; }
    let door = if this.wall == 2 { 6 } else { 9 };
    if me.every(every) { me.drop(door + 1); me.effect(door, 1); this.opens = me.age + 1000; }
    if this.opens == () || me.age < this.opens { return; }
    this.opens = ();
    me.wear(door + 1, 1);
    // They throw to either side, though the bunker does not turn.
    let left = me.left;
    me.face(prey[0].x < me.x);
    switch me.pick(3) {
        0 => me.fling("monster/goblin/particle/fastthrowstone.ptl", 1048, 35, 1, 45),
        1 => me.fling("passiveobject/common/particle/icemissile.ptl", 30057, 35, 1, 45, #{ level: me.number(9) }),
        _ => me.fling("passiveobject/common/particle/firemissile.ptl", 30047, 35, 1, 45, #{ level: me.number(10) }),
    }
    me.face(left);
}

fn over(me) { me.play("etc", this.wall); }
