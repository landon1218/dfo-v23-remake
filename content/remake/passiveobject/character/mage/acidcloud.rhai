// The cloud of Acid Rain (23041): 3 the flask that bursts, then the cloud gathers and hangs there (4) with sparks (0-2).
fn start(me) {
    me.effect(3, 1);
    this.raining = false;
}

fn rain(me) {
    let drops = if this.roll == 0 { "failed" } else { "" };
    let folder = "passiveobject/character/mage/particle/";
    me.burst(folder + "acidrain" + drops + ".ptl", 0, 0, 100);
    me.burst(folder + "acidraindrop" + drops + ".ptl", 0, 0, -me.z);
}

fn tick(me) {
    if this.raining != true { return; }
    if me.every(1000) { this.rain(me); }
    if me.every(this.rain_gap) { me.again(); }
    if this.roll != 2 || !me.every(this.bolt_gap) { return; }
    let foes = me.foes(this.wide, this.wide, this.deep);
    let at = [me.random(-this.wide, this.wide), me.random(-this.deep, this.deep)];
    if foes.len > 0 {
        let foe = foes[me.pick(foes.len)];
        at = [(foe.x - me.x) * me.ahead, foe.y - me.y];
    }
    me.effect(me.pick(3), 1);
    me.make(23042, at[0], at[1], -me.z, #{ power: this.bolt });
}

fn hit(me, foe) {
    foe.boost("acidcloud", this.less[0], #{
        equipment_physical_attack: -this.less[1], equipment_physical_defense: -this.less[2], water_resistance: -this.less[3],
    });
}

fn over(me) {
    if this.raining == true {
        me.sound("ACIDCLOUD_DISAPPEARANCE");
        return me.done();
    }
    this.raining = true;
    me.play("etc", 4);
    me.strike(0);
    me.power(this.rain);
    this.rain(me);
    me.last(me.age + this.life);
}
