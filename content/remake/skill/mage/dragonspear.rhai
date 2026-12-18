// Gold Dragon Spear: pierces enemies with a golden spear, detonates 7 Dragon Chasers (23031) around them,
// and finishes with a massive final explosion (23032).
// Columns: 0 thrust %, 1 chaser power, 2 atk speed %, 3 chaser size %, 4 final power, 5 final size %. Fixed: 0 chaser count (7).
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 17);
        me.haste(1 + me.info(2) / 100);
        me.armor("super");
        me.invincible(800);
        me.strike(15);
        me.percent(me.info(0));
        me.slide(260, 500);
        this.held = [];
        this.blasted = false;
        return;
    }
    me.stop();
    me.disarm();
    let count = max(1, me.fixed(0).to_int());
    let gap = max(60, me.tuned("ds chaser term"));
    let dist = max(60, me.tuned("ds chaser distance"));
    for i in 0..count {
        let ang = i * 360.0 / count * PI() / 180;
        me.make(23031, 90 + dist * ang.cos(), dist * ang.sin() * 0.4, 50, #{
            after: i * gap,
            power: me.info(1),
            size: me.info(3),
        });
    }
    let final_at = count * gap + max(200, me.tuned("ds final bomb delay"));
    me.make(23032, 90, 0, 40, #{ after: final_at, power: me.info(4), size: me.info(5) });
    me.last(final_at + max(200, me.tuned("ds last delay")));
}

fn hit(me, foe) {
    if me.stage == 0 && me.hold(foe, 90, 0, 35) {
        this.held.push(foe);
    }
}

fn over(me) {
    if me.stage == 0 {
        me.enter(1);
    } else {
        for foe in this.held { me.throw_off(foe, 300, 350); }
        this.held = [];
        me.done();
    }
}

fn leave(me) {
    for foe in this.held { me.release(foe); }
    this.held = [];
}
