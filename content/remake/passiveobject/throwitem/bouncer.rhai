// Weatherspoon Disk and its like (50400 to 50404). `[int data]`: it gets faster by so much each time it bounces, up to
// so much. That it bounces off walls and the edges of the map, and the five seconds of its particle file, make up its way.
fn start(me) {
    if me.stage == 0 { this.speed = 600; this.way = 1; this.x = (); }
    me.last(5000);
    me.move_at(this.speed, 0, 0);
}

fn tick(me) {
    if this.bouncing == true && me.finished { this.bouncing = false; me.play("stand"); }
    // Where it cannot go on it turns around.
    if me.shift(this.way * 4, 0) { me.shift(-this.way * 4, 0); return; }
    this.way = -this.way;
    this.speed = min(me.number(1), this.speed + me.number(0));
    me.move_at(this.speed * this.way, 0, 0);
    me.again();
    me.play("etc", 0);
    this.bouncing = true;
}

fn over(me) { if me.age >= 5000 { me.done(); } }
