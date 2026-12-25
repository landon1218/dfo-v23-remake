// The Raging Flame Furnace (23056): it is put up (0 the pump) and then burns: 1 its body, 2 its eyes, 3 the pump, 4 its fire
// or 5-6 that of a great one, whose bulb is 7, 8 the dust of the pump and 9 the smoke of a failure.
fn start(me) {
    me.effect(0, 1);
    this.runs = false;
    me.sound("HFURNACE_CREATE");
    me.last(1000);
}

fn tick(me) {
    if !this.runs { return; }
    let m = me.master;
    if m == () || !m.using("heatingfurnace") { return this.blow_up(me); }
    if me.age < this.next { return; }
    this.next = me.age + this.by_mash(this.gaps[0], this.gaps[1], m.recall("furnace"), this.taps);
    if this.roll == 0 { me.effect(9, 1); }
    // Two coals for a failure, three for a success, four for a great one, scattered about where the keys point: a guess.
    let hits = #{};
    for i in 0..(2 + this.roll) {
        let far = m.recall("furnace x") * 130 + (if i % 2 == 0 { 1 } else { -1 }) * me.random(40, 170);
        let deep = m.recall("furnace y") * 40 + me.random(-40, 40);
        me.make(23058, 20, 0, 110, #{
            roll: this.roll, worth: this.coal, wide: this.coal_size, fly: [far, deep, me.random(420, 520)],
        });
    }
}

fn blow_up(me) {
    if this.blown == true { return; }
    this.blown = true;
    me.burst("passiveobject/character/mage/particle/heatingfurnacedestroy.ptl", 0, 0, 40);
    for n in 1..=2 { me.burst("passiveobject/character/mage/particle/heatingfurnaceparticle-" + n + ".ptl", 0, 0, 0); }
    me.make(if this.roll == 2 { 23061 } else { 23057 }, 0, 0, 0, #{ power: this.blast, size: this.blast_size });
    me.shake(10, 350);
    me.done();
}

fn over(me) {
    if this.runs { return; }
    this.runs = true;
    this.next = me.age;
    me.play("etc", 1);
    for n in [2, 3] { me.wear(n, 1); }
    for n in [[], [4], [5, 6, 7]][this.roll] { me.wear(n, 1); }
    me.wear(8, -1);
    me.sound(["HFURNACE_FAIL", "HFURNACE_SUCC_LOOP", "HFURNACE_GREAT_LOOP"][this.roll]);
    me.last(60000);
}
