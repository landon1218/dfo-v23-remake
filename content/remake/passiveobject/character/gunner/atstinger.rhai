// The rocket of the FM-92 mk2 Lancer (22260). It strikes nobody: it comes apart, and its bombs do.
fn start(me) {
    me.wear(0, 1);
}

fn tick(me) {
    if this.apart == true || me.age < this.soonest { return; }
    if me.age < this.latest && me.recall("apart") <= 0 { return; }
    this.apart = true;
    me.drop(0);
    me.sound("STINGER_SEPARATE");
    me.play("etc", 2);
    me.effect(1, 1);
    me.burst("passiveobject/character/gunner/particle/stingerdisjoint.ptl", 0, 0, 0);
    for i in 0..this.count.to_int() {
        // Spread out ahead and in depth, two and two.
        me.fling("passiveobject/character/gunner/particle/atstingersub.ptl", this.bomb, i * 25 - 40, (i % 2) * 50 - 25, 0, #{
            percent: this.part,
            plus: this.more,
            raise: this.lift,
        });
    }
    me.last(me.age + 300);
}

fn land(me) { me.done(); }
fn over(me) { if this.apart == true { me.done(); } }
