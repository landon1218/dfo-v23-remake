// The Florae Collider (23054): it is put up (0-3) and then runs: body 4-6, needles 7-10, bulbs for a success 11-12 and a
// great one 13, electricity for a failure, a success and a great one 14-16, wheel 17-19 and its sparks 20-21; the box of
// each stroke (22) is not in use, as it strikes those it picks.
const ANI = "passiveobject/character/mage/animation/fluorecollider/";

fn start(me) {
    me.play("etc", 0);
    me.effect(1, 1);
    me.effect(2, 1);
    this.both_halves(me, global::ANI + "create_area");
    this.runs = false;
    me.last(900);
}

fn tick(me) {
    if !this.runs { return; }
    let m = me.master;
    if m == () || !m.using("fluorecollider") { return this.blow_up(me); }
    if me.every(100) { this.both_halves(me, global::ANI + "fluore_collider_area"); }
    if !me.every(this.gap) { return; }
    let left = this.by_mash(this.least, this.most, m.recall("collider"), this.taps).to_int();
    if m.recall("collider") > 2 { for n in [20, 21] { me.effect(n, 1); } }
    let foes = me.foes(this.wide, this.wide, this.wide * 0.4);
    let x = me.x;
    foes.sort(|a, b| if abs(a.x - x) < abs(b.x - x) { -1 } else { 1 });
    me.again();
    for foe in foes {
        if left <= 0 { break; }
        if foe.z > this.high { continue; }
        left -= 1;
        this.zap(me, foe);
        for other in foes {
            if other == foe || abs(other.x - foe.x) > this.draw[0] / 2 { continue; }
            let far = max(-this.draw[1], min(this.draw[1], foe.x - other.x)) * this.gap / 1000;
            let deep = max(-this.draw[2], min(this.draw[2], foe.y - other.y)) * this.gap / 1000;
            me.pull(other, far * me.ahead, deep, this.gap);
        }
    }
}

fn zap(me, foe) {
    me.hit(foe);
    foe.scene(global::ANI + "thunder_spark", 0, 1, foe.height / 2);
    foe.scene(global::ANI + "shock", 0, 1, 0);
    // The bolt from the machine, as long as the way is.
    let turned = (foe.x - me.x) * me.ahead < 0;
    if turned { me.turn(); }
    let n = max(1, min(7, (abs(foe.x - me.x) / 43 + 0.5).to_int()));
    me.scene(global::ANI + "thunder" + n, 0, foe.y - me.y, foe.z + foe.height / 2);
    if turned { me.turn(); }
}

fn blow_up(me) {
    if this.blown == true { return; }
    this.blown = true;
    me.burst("passiveobject/character/mage/particle/fluorecolliderdestroy.ptl", 0, 0, 40);
    for n in 1..=2 { me.burst("passiveobject/character/mage/particle/fluorecolliderparticle-" + n + ".ptl", 0, 0, 0); }
    for i in 0..3 { me.make(23055, (i - 1) * 50, 0, 0, #{ power: this.blast }); }
    me.shake(9, 300);
    me.done();
}

fn over(me) {
    if this.runs { return; }
    this.runs = true;
    me.play("etc", 4);
    for n in [17] { me.wear(n, -1); }
    for n in [5, 6, 7, 8, 9, 10, 14 + this.roll, 18, 19] { me.wear(n, 1); }
    for n in [[], [11, 12], [13]][this.roll] { me.wear(n, 1); }
    me.strike(0);
    me.power(this.worth);
    me.reaction("damage");
    if this.lightning != () { me.status("lightning", this.lightning); }
    me.sound("COLLIDER_LOOP");
    me.last(60000);
}
