// The circle of Arctic Burst (23027): appears, strikes when told, and melts (client 006602a0, 00660690). Its pictures are
// drawn for 500 px across.
fn start(me) {
    me.size(this.wide * 0.2);
    if me.stage == 0 {
        this.struck = 0;
        me.within(me.fixed(0));
        me.disarm();
        return;
    }
    if me.stage == 1 {
        me.play("etc", 0);
        me.strike("passiveobject/character/mage/attackinfo/icefield.atk");
        me.percent(this.percent);
        me.disarm();
        me.wear("passiveobject/character/mage/animation/icefieldfloorappear", -5);
        me.last(600000);
        return;
    }
    me.disarm();
    me.drop("passiveobject/character/mage/animation/icefieldfloorappear");
    me.play("etc", 1);
}

// Spikes at random places, a quarter of the circle after the other.
fn spike(me, n) {
    let path = "passiveobject/character/mage/animation/icefield";
    let wide = this.wide / 2 - 90;
    let x = me.random(0, wide) * (if n % 2 == 0 { 1 } else { -1 });
    let y = me.random(0, wide * 0.29) * (if n / 2 % 2 == 0 { 1 } else { -1 });
    let look = 1 + me.pick(2);
    me.scene(path + "normal" + look, x, y, 0);
    me.scene(path + "dodge" + look, x, y, 0);
    me.scene(path + "dust" + look, x, y, 0);
    me.scene(path + "lighting", x, y, 0);
}

fn tick(me) {
    if me.stage == 0 && me.recall("strikes") > 0 { return me.enter(1); }
    if me.stage != 1 { return; }
    if me.recall("strikes") > this.struck {
        this.struck += 1;
        me.strike("passiveobject/character/mage/attackinfo/icefield.atk");
        me.percent(this.percent);
        this.ebbs = me.age + 100;
        this.spikes = 4;
    } else if this.ebbs != () && me.age > this.ebbs {
        me.disarm();
        this.ebbs = ();
    }
    if this.spikes > 0 && me.every(50) {
        this.spikes -= 1;
        this.spike(me, this.spikes);
    }
    if this.slow > 0 && me.every(250) {
        for foe in me.foes_round(this.wide / 2) {
            if foe.z <= me.fixed(6) { foe.boost("arctic burst", 300, #{ move_speed: -this.slow }); }
        }
    }
    if me.recall("ends") > 0 && this.ebbs == () { me.enter(2); }
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}
