// The head of Raging Light Dragon: it goes where its maker's direction keys say and draws its body along its path.
fn start(me) {
    this.trail = [];
    this.made = false;
    this.way = 0;
}

fn tick(me) {
    if me.every(this.every) { me.again(); }
    if !this.made {
        this.made = true;
        for i in 0..(this.parts - 1).to_int() {
            let tail = i == (this.parts - 2).to_int();
            me.make(if tail { 21043 } else { 21042 }, 0, 0, 0, #{
                power: if tail { this.tail } else { this.body }, size: this.size, life: this.life, every: this.every,
            });
        }
    }
    let master = me.master;
    let away = (me.x - master.x).abs() > this.far;
    if master == () || !master.alive || away || !master.using("lightningdragon") { return this.end(me); }
    // Straight on, aslant with forward held, or turning with only up or down.
    let up = master.way_y;
    let speed = if up == 0 { this.speeds[0] } else if master.way_x * me.ahead > 0 { this.speeds[1] } else { this.speeds[2] };
    me.move_at(speed[0], speed[1] * up, 0);
    let way = if up == 0 { 0 } else if speed == this.speeds[1] { up } else { up * 2 };
    if way != this.way {
        this.way = way;
        me.play("etc", switch way { -2 => 2, -1 => 1, 1 => 6, 2 => 7, _ => 0 });
    }
    this.trail.insert(0, [me.x, me.y]);
    let gap = 6;
    this.trail.truncate(this.parts.to_int() * gap + 1);
    let k = 1;
    for part in me.made(0) {
        let at = this.trail[min(k * gap, this.trail.len - 1)];
        part.shift_to(at[0], at[1]);
        k += 1;
    }
}

fn end(me) {
    for part in me.made(0) { part.fade(0); }
    me.done();
}

fn over(me) {}
