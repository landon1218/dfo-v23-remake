// Hell Breath: `[int data]` says that it strikes three times, first after 600 ms and then every 300.
fn start(me) {
    me.disarm();
    me.last(2000);
    this.left = 3;
}

fn tick(me) {
    if me.after(200) {
        for n in 1..=4 { me.burst("passiveobject/creature/belzebuite/particle/belzebuite_skill_breath_" + n + ".ptl", 0, 0, 0); }
        me.sound("BELZEBUITE_SKILL_022");
    }
    if me.age >= 600 && this.left > 0 && me.every(300) {
        this.left -= 1;
        me.make(60026, 0, 0, 0, #{ poison: this.poison });
    }
}

fn over(me) { me.done(); }
