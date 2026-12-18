// Ducking Dash: crouches and slides forward, slowing evenly to a stop, up or down as the keys say.
// Columns: 0 and 1 how far across and in depth, 2 in how many ms. Fixed: 0 rest after.
// Code: 00707140 (state 0x15, speed 2 * distance / time, braking evenly to 0).
fn start(me) {
    me.play("etc", 2);
    let ms = max(1, me.info(2));
    let across = 2000.0 * me.info(0) / ms;
    let deep = 2000.0 * me.info(1) / ms;
    me.slide(across, across * 1000 / ms);
    this.deep = deep * me.way_y;
    this.ms = ms;
    me.last(ms + me.fixed(0));
    me.sound("R_PR_DDASH");
    me.sound("DDASH");
}

fn tick(me) {
    if this.deep == 0 || me.age >= this.ms { return; }
    let speed = this.deep * (1 - me.age / this.ms);
    me.shift(0, speed / 60);
}

fn frame(me, n) { if n == 1 { me.scene("ducking", 0, 0, 0); } }
