// The eye opens once more in the dark; it flashes, the air cracks like glass, and all of it breaks. Times: `we finish ...`
// in data/skill/swordman.sd.
const EYE = 170;

fn fx(name) { "passiveobject/character/swordman/animation/waveeye/" + name }

fn start(me) {
    me.play("etc", 0);
    me.disarm();
    me.pause();
    me.darken(100);
    this.cracks = 0;
    for n in 1..=2 { me.wear(fx("finisheyehorror" + n + "#!"), n, 0, -global::EYE); }
}

fn tick(me) {
    let open = this.ms + this.light;
    if me.after(open) {
        me.effect(fx("finisheyelight"), 3, 0, -global::EYE);
        me.flash([50, 50, 300, 200, 255, 60, 60]);
        for n in 1..=2 { me.drop(fx("finisheyehorror" + n + "#!")); }
        me.burst("passiveobject/character/swordman/particle/waveeyefinishflash.ptl", 0, 0, 0);
    }
    let from = me.tuned("we finish glass start time");
    let breaks = me.tuned("we finish break time");
    if me.age >= from && me.age < breaks && me.every(180) && this.cracks < 7 {
        this.cracks += 1;
        let x = me.random(-220, 220);
        let y = -me.random(20, 260);
        for n in 1..=2 { me.wear(fx("finishglass" + n + "#" + this.cracks + "!"), 100 + n, x, y); }
    }
    if me.age < breaks { return; }
    me.strike_as("stand", 0);
    me.sound("A_GLASS_BREAK");
    me.sound("A_FINISH");
    me.power(this.power);
    for foe in me.foes_round(600) { me.hit(foe); }
    me.shake(10, 600);
    me.flash([50, 50, 300, 255, 255, 255, 255]);
    me.scene(fx("finishglassbreak"), 0, 60, 130);
    me.burst("passiveobject/character/swordman/particle/waveeyefinishbigglass.ptl", 0, 60, 130);
    me.burst("passiveobject/character/swordman/particle/waveeyefinishsmallglass.ptl", 0, 60, 130);
    if me.master != () { me.master.darken(0); }
    me.done();
}

fn over(me) {}
