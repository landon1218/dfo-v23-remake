// The Enhanced Magic Missile (23043). It has five heads, from flying away from the viewer (0) over ahead (2) to coming
// closer (4), each of a dark layer, a light one (5-9) and a glow (10-14), and a tail for each. How fast it flies is a guess.
const SPEED = 700;

fn start(me) {
    me.strike(0);
    if this.lightning != () { me.status("lightning", this.lightning); }
    this.n = 0;
    this.head = -1;
    this.foe = this.nearest(me, 0, this.far, this.wide, 0);
    me.move_at(global::SPEED, 0, 0);
    this.look(me, 2);
    me.last(if this.foe == () { this.far / global::SPEED * 1000 } else { 6000 });
}

fn nearest(me, behind, ahead, deep, but) {
    let best = ();
    let least = 1000000.0;
    for foe in me.foes(behind, ahead, deep) {
        if foe.id == but || foe.z > this.high { continue; }
        let far = abs(foe.x - me.x) + abs(foe.y - me.y);
        if far < least { least = far; best = foe; }
    }
    best
}

fn look(me, head) {
    if head == this.head { return; }
    if this.head >= 0 { for n in [5, 10] { me.drop(this.head + n); } }
    this.head = head;
    me.play("etc", head);
    me.wear(head + 5, 1);
    me.wear(head + 10, 1);
}

fn tick(me) {
    if me.every(50) { me.scene("enhancedmagicmissile/tail" + (this.head + 1), 0, -1, 0); }
    let foe = this.foe;
    if foe == () { return; }
    if !foe.alive { return this.go_on(me, foe.id); }
    let way = [foe.x - me.x, foe.y - me.y, foe.z + foe.height / 2 - me.z];
    let far = sqrt(way[0] * way[0] + way[1] * way[1] + way[2] * way[2]);
    if far <= global::SPEED / 60.0 + 4 {
        me.percent(this.worth * this.shares[this.n] / 100);
        me.plus(this.more * this.shares[this.n] / 100);
        me.again();
        me.hit(foe);
        this.n += 1;
        return this.go_on(me, foe.id);
    }
    if way[0] * me.ahead < 0 { me.turn(); }
    let speed = global::SPEED / far;
    me.move_at(way[0] * me.ahead * speed, way[1] * speed, way[2] * speed);
    let steep = atan(way[1] / max(1.0, abs(way[0]))) * 57.3;
    this.look(me, if steep < -67 { 0 } else if steep < -22 { 1 } else if steep < 22 { 2 } else if steep < 67 { 3 } else { 4 });
}

// To the next one. Whoever stands alone is struck only once.
fn go_on(me, last) {
    if this.n >= this.shares.len { return me.done(); }
    this.foe = this.nearest(me, this.chain, this.chain, this.chain, last);
    if this.foe == () { me.done(); }
}

fn over(me) { me.done(); }
