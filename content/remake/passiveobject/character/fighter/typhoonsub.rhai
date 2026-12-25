// The twister of Giant Twister. It goes where its maker goes and draws enemies in, round and up, hurting them; at the
// end it bursts and throws them down.
fn start(me) {
    if me.stage == 1 { return; }
    this.caught = [];
    this.turns = [];
    this.far = [];
    this.high = [];
    if this.lifted { this.draw_in(me, this.foe); }
    me.strike(-1);
    me.wear("typhoon/spincore", -1);
    for n in 1..=3 { me.pour("typhoon" + n, 0, 0, 0); }
    me.pour("typhoonpaper1", 0, 0, 0);
}

fn draw_in(me, foe) {
    if !me.hold(foe, 70, 0, 0) { return false; }
    this.caught.push(foe);
    this.turns.push(0.0);
    this.far.push(min(200.0, max(70.0, abs(foe.x - me.x))));
    this.high.push(foe.z);
    true
}

fn tick(me) {
    let master = me.master;
    if me.stage == 1 { return; }
    if master != () && master.alive { me.shift_to(master.x, master.y); }
    if me.recall("burst") > 0 { return this.burst(me); }
    let dt = 1.0 / 60;
    // Those caught go round, closer and higher.
    for i in 0..this.caught.len {
        let foe = this.caught[i];
        if !foe.alive { continue; }
        let far = max(me.tuned("tp min distance"), this.far[i] - me.tuned("tp distance velocity") * dt);
        let part = (far - me.tuned("tp min distance")) / (me.tuned("tp max distance") - me.tuned("tp min distance"));
        let round = lerp(me.tuned("tp min round time"), me.tuned("tp max round time"), part, 1);
        this.far[i] = far;
        this.turns[i] += 6.2832 * dt * 1000 / round;
        this.high[i] = min(me.tuned("tp max height"), this.high[i] + me.tuned("tp height velocity") * dt);
        me.hold(foe, this.turns[i].cos() * far, this.turns[i].sin() * far * 0.5, this.high[i]);
        me.pose(foe, "damage", 0, this.turns[i].sin() > 0);
    }
    // Others are drawn in until they are near enough to go round.
    for foe in me.foes(this.reach, this.reach, this.reach * 0.5) {
        if foe.held || foe.z > this.high_reach() { continue; }
        let gap = abs(foe.x - me.x);
        if gap < me.tuned("tp min distance") && this.draw_in(me, foe) { continue; }
        let x = if foe.x < me.x { this.pull[0] } else { -this.pull[0] };
        let y = if foe.y < me.y { this.pull[1] } else { -this.pull[1] };
        me.pull(foe, x * me.ahead, y, 100);
    }
    if me.every(this.every) {
        for foe in this.caught {
            if !foe.alive { continue; }
            me.strike("passiveobject/character/fighter/attackinfo/typhoonsubspin.atk");
            me.power(if foe == this.foe { this.direct } else { this.indirect });
            me.hit(foe);
        }
        me.disarm();
    }
}

fn high_reach() { if this.reach_high == () { 300 } else { this.reach_high } }

fn burst(me) {
    me.enter(1);
    me.drop("typhoon/spincore");
    for n in 1..=3 { me.stem("typhoon" + n); }
    me.stem("typhoonpaper1");
    me.burst("passiveobject/character/fighter/particle/typhoonpaper2.ptl", 0, 0, 0);
    me.play("etc", 0);
    me.effect(1, -1);
    me.strike(0);
    let width = me.recall("width");
    for foe in this.caught {
        if !foe.alive { continue; }
        me.power(if foe == this.foe { me.recall("power") } else { me.recall("splash") });
        me.release(foe);
        me.hit(foe);
    }
    me.power(me.recall("splash"));
    for foe in me.foes(width / 2, width / 2, width / 4) {
        if !this.caught.contains(foe) { me.hit_once(foe); }
    }
    me.disarm();
    this.caught = [];
}

fn over(me) { if me.stage == 1 { me.done(); } }
