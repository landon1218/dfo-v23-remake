// G-1 Corona (22247): flies beside him and shoots when he attacks or someone stands before it. `[etc motion]`: 0 and 1 are
// the machine, 2 its light when it shoots, 3 and 4 how it comes and goes.
fn start(me) {
    me.play("etc", 0);
    me.wear(1, 1);
    me.effect(3, 1);
    this.next = 200.0;
    me.last(this.life);
}

fn tick(me) {
    me.remember("left", this.life - me.age);
    let m = me.master;
    if m == () || !m.alive { return me.done(); }
    me.face(m.left);
    // It follows softly.
    me.shift_to(me.x + (m.x - m.ahead * 25 - me.x) * 0.15, me.y + (m.y - me.y) * 0.15);
    me.set_height(m.z + 95 + 4 * (me.age / 300).sin());
    if me.age < this.next || !(m.doing("attack") || m.doing("jump attack") || !me.foes(0, 420, 50).is_empty()) { return; }
    this.next = me.age + this.gap;
    me.effect(2, 1);
    me.sound("G1_SHOT");
    me.fling("passiveobject/character/gunner/particle/g1.ptl", 22248, 25, 0, 0, #{
        part: this.part, stop: this.stop, blast_size: this.blast_size,
    });
}

fn over(me) { if me.age >= this.life { me.done(); } }
