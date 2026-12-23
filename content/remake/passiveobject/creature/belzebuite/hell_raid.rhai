// Hell Raid: `[int data]` has when it first strikes (1400 ms), how long between blows (200) and how far it reaches
// (300). That there are three blows follows from the text, which has three times the chance of each.
fn start(me) {
    me.last(3000);
    this.left = 3;
    me.effect(0, -1); me.effect(1, -1); me.effect(2, -1);
}

fn tick(me) {
    let home = "passiveobject/creature/belzebuite/particle/belzebuite_overskill_";
    if me.after(200) { for part in ["part", "inazuma", "dark"] { me.burst(home + part + ".ptl", 0, 0, 0); } }
    if me.after(1200) { me.burst(home + "exp.ptl", 0, 0, 0); me.sound("BELZEBUITE_SKILL_CRASH"); }
    if me.age >= 1400 && this.left > 0 && me.every(200) {
        this.left -= 1;
        me.strike_as("own", 0);
        me.status("poison", this.poison);
        for foe in me.foes_round(300) { me.hit(foe); }
        me.disarm();
    }
}

fn over(me) { me.done(); }
