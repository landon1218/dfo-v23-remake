// A light of Florae Circle (23010). Its particle file: a circle that grows from 50 to 100 px while one round slows from
// 1500 to 3000 ms, both over 5000 ms and on like that after (formula: client 008bbad0).
fn start(me) {
    me.last(this.flight);
    me.wear(0, 1);
    me.sound("LAUNCH_FLUORESCENT");
    this.x = me.x;
    this.y = me.y;
    this.circle(me);
}

fn circle(me) {
    let part = me.age / 5000;
    let a = me.age * 2 * PI() / (1500 + 750 * part) + this.phase * PI() / 180;
    let wide = 50 + 50 * part;
    me.shift_to(this.x + wide * a.sin(), this.y + wide * a.cos());
}

fn tick(me) { this.circle(me); }

fn over(me) { me.done(); }
