// Sword Storm's blows, and its swords, which fly out as light and then stand in the ground or hang in the air until used.
const FX = "character/swordman/effect/animation/hundredsword/";

fn start(me) {
    if this.sword != () {
        me.disarm();
        me.pause();
        me.last(20000);
        // The picture of the object itself is not wanted: only the sword is.
        me.play("etc", 9);
        me.dart(#{ head: global::FX + "light1", tail: global::FX + "lighttail", from: this.from, up: this.high, ms: 300, bow: 60 });
        return;
    }
    me.power(this.power);
    me.reaction("damage");
    for foe in me.foes_round(this.reach) {
        foe.scene("passiveobject/character/swordman/animation/hundredswordhit", 0, 1, 40);
        me.hit(foe);
    }
    me.disarm();
}

fn tick(me) {
    if this.sword == () { return; }
    let kind = "#" + [0, 1, 2, 3, 5][this.kind];
    if me.after(300) {
        if this.high > 0 {
            me.effect(global::FX + "light3", 3, 0, -this.high);
            me.wear(global::FX + "swordairglow", -1, 0, -this.high);
            for n in 1..=2 { me.wear(global::FX + "swordair" + n + kind, n, 0, -this.high); }
        } else {
            for n in 1..=2 {
                me.wear(global::FX + "swordland" + n + kind + "!", n);
                me.effect(global::FX + "swordlandglow" + n, n + 2);
            }
        }
    }
    if me.recall("used") >= this.sword || me.master == () || !me.master.using("hundredsword") {
        for n in 1..=2 { me.scene(global::FX + "sworddisappear" + n, 0, n, this.high + 40); }
        me.done();
    }
}

fn over(me) { me.done(); }
