// Rolling stones (262 to 264, 1017 to 1019). `[int data]`, for the first and the last level: how hard they strike, by what the
// damage of a blow (times 100) is divided for the speed it gives them, which way they roll from the start (0: they lie still,
// 1: left, 2: right), how much they withstand, and their size. That they break at a wall and how fast those are that roll
// from the start are guesses.
fn start(me) {
    me.size(me.number(7));
    me.toughen(this.scaled(me, 5, 6));
    me.disarm();
    if me.number(4) > 0 { this.roll(me, me.number(4) == 1, this.scaled(me, 0, 1)); }
}

fn roll(me, left, power) {
    this.way = if left { -1 } else { 1 };
    this.speed = clamp(power * 100 / max(1.0, this.scaled(me, 2, 3)), 80.0, 700.0);
    if left { me.play("stand"); } else { me.play("etc", 0); }
    me.strike_as("stand", 0);
    me.power(this.scaled(me, 0, 1));
    me.move_at(this.speed * this.way * me.ahead, 0, 0);
    me.sound("TRAP_STONE_BEGIN");
}

fn clamp(n, low, high) { max(low, min(high, n)) }

fn tick(me) {
    if this.way == () { return; }
    if me.every(1000) { me.again(); }
    // At a wall it breaks.
    let on = this.way * me.ahead * 6;
    if me.shift(on, 0) { me.shift(-on, 0); return; }
    me.sound("TRAP_STONE_BREAK");
    this.shatter(me);
}

fn shatter(me) {
    let small = if me.number(7) < 100 { "small" } else { "" };
    me.burst("passiveobject/mapobject/trap/particle/" + small + "rollingstonedestroy.ptl", 0, 0, 40);
    me.done();
}

fn hurt(me, foe, amount) {
    if me.hp <= 0 { this.shatter(me); return; }
    me.sound("TRAP_STONE_HIT");
    this.roll(me, foe.x > me.x, amount);
}

fn leave(me) { if me.hp <= 0 { me.sound("TRAP_STONE_BREAK"); } }
fn over(me) { }
