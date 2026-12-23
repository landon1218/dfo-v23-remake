// Acid Rain: `[int data]` has its time, when it first strikes, how often it does and how far it reaches.
fn start(me) {
    me.last(6000);
    for part in ["acidrain", "acidraindrop", "smoke"] {
        me.burst("passiveobject/creature/haagenti/particle/" + part + ".ptl", 0, 0, 0);
    }
}

fn tick(me) {
    if me.after(700) { this.falling = true; this.left = 8; }
    if this.falling == true && this.left > 0 && (this.left == 8 || me.every(660)) {
        this.left -= 1;
        me.again();
        for foe in me.foes_round(300) { me.hit(foe); }
    }
}

fn over(me) { me.done(); }
