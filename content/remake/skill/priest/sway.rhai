// Sway: a quick step back, slowing evenly to a stop, up or down as the keys say. Columns: 0 and 1 how far across and in
// depth, 2 in how many ms. Fixed: 0 rest after. Code: 00712390 state 0x16 (speed 2 * distance / time, braking to 0).
fn ready(me) { this.planted(me) }

fn start(me) {
    me.play("etc", 3);
    let ms = max(1, me.info(2));
    let across = 2000.0 * me.info(0) / ms;
    let deep = 2000.0 * me.info(1) / ms;
    me.slide(-across, across * 1000 / ms);
    this.deep = deep * me.way_y;
    this.ms = ms;
    me.last(ms + me.fixed(0));
    me.sound("PR_SWAY");
    me.sound("SWAY");
}

// In depth the same even slowing, step by step.
fn tick(me) {
    if this.deep == 0 || me.age >= this.ms { return; }
    let speed = this.deep * (1 - me.age / this.ms);
    me.shift(0, speed / 60);
}

fn frame(me, n) { if n == 1 { me.scene("sway", 0, 0, 0); } }
