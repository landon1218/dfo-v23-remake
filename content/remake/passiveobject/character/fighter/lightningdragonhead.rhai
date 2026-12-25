// The head of Raging Light Dragon: it goes where its maker's direction keys say and draws its body along its path.
// It has ten headings, from 0 straight ahead over 2 (up) and 5 (back) round to 9; each has a head and a tail of its own.
// Every `turns` ms it turns by one toward where the keys point; that it takes one at a time is a guess.
const ALONG = [1, 1, 1, -1, -1, -1, -1, -1, 1, 1];
const DEEP = [0, -1, -1, -1, -1, 0, 1, 1, 1, 1];
const KIND = [0, 1, 2, 2, 1, 0, 1, 2, 2, 1];

fn start(me) {
    this.trail = [];
    this.made = false;
    this.heading = 0;
    this.n = 0;
}

fn tick(me) {
    if me.every(this.every) { me.again(); }
    let last = (this.parts - 2).to_int();
    if !this.made {
        this.made = true;
        for i in 0..=last {
            me.make(if i == last { 21043 } else { 21042 }, 0, 0, 0, #{
                power: if i == last { this.tail } else { this.body }, size: this.size, life: this.life, every: this.every,
                spark: i % 3,
            });
        }
    }
    let master = me.master;
    if master == () || !master.alive || abs(me.x - master.x) > this.far || !master.using("lightningdragon") {
        return this.end(me);
    }
    if me.every(this.turns) { this.turn(me, master.way_x * me.ahead, master.way_y); }
    let h = this.heading;
    let speed = this.speeds[global::KIND[h]];
    me.move_at(speed[0] * global::ALONG[h], speed[1] * global::DEEP[h], 0);
    this.trail.insert(0, [me.x, me.y, h]);
    let gap = 6;
    this.trail.truncate(this.parts.to_int() * gap + 1);
    let k = 1;
    for part in me.made(0) {
        let at = this.trail[min(k * gap, this.trail.len - 1)];
        part.shift_to(at[0], at[1]);
        if k == last + 1 && part.recall("heading") != at[2] {
            part.remember("heading", at[2]);
            part.play("etc", at[2]);
        }
        k += 1;
    }
}

// Toward the heading that the keys mean, by the shorter way round.
fn turn(me, x, y) {
    if x == 0 && y == 0 { return; }
    let h = this.heading;
    let back = h >= 3 && h <= 7;
    let to = if y == 0 { if x > 0 { 0 } else { 5 } }
        else if y < 0 { if x > 0 { 1 } else if x < 0 { 4 } else if back { 3 } else { 2 } }
        else { if x > 0 { 9 } else if x < 0 { 6 } else if back { 7 } else { 8 } };
    if to == h { return; }
    this.heading = (h + if (to - h + 10) % 10 <= 5 { 1 } else { 9 }) % 10;
    me.play("etc", this.heading);
}

fn end(me) {
    for part in me.made(0) { part.fade(0); }
    me.done();
}

fn over(me) {}
