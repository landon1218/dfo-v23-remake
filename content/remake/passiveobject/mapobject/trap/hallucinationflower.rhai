// Hallucination flowers (1006, 1007). A later, scripted copy of them (`actionobject/trap/grim_flowerright.obj`) shows what
// they do: they open for whoever comes within 60 px, breathe out as their sixth picture begins, and lose their blossom when
// struck. `[int data]`: which way it looks, how long until it does something again, the level of the fire it leaves when it
// burns, and size and strength of the explosion then. That it breathes out confusing gas (48021) follows from its name.
fn start(me) {
    this.endure(me);
    me.face(me.number(0) == 0);
    for n in 0..6 { me.drop(n); }
    switch me.stage {
        0 => me.wear(0, 1),
        1 => me.wear(1, 1),
        2 => (),
        3 => {
            me.burst("passiveobject/mapobject/trap/particle/dendroidflowerdestroy.ptl", 0, 0, 0);
            me.wear(4, 1);
        }
        _ => me.wear(2, 1),
    }
}

fn tick(me) {
    if me.stage == 0 && !me.foes(60, 60, 60).is_empty() { me.enter(1); return; }
    if me.stage == 1 {
        if me.after(1110) { me.make(48021, 20, 0, 40); }
        if me.age >= 1880 { me.enter(2); }
    } else if me.stage == 2 && me.age >= this.soon(me, me.number(1)) || me.stage == 3 && me.age >= this.soon(me, me.number(1)) {
        me.enter(4);
    } else if me.stage == 4 && me.age >= 1000 {
        me.enter(0);
    }
}

fn over(me) { }

fn hurt(me, foe, amount) {
    this.endure(me);
    if me.hit_by_element == 1 {
        me.make(1070, 0, 0, 30, #{ size: me.number(3), power: me.number(4) });
        me.make(40006, 0, 0, 0, #{ level: me.number(2) });
        me.done();
    } else if me.stage < 2 {
        me.enter(3);
    }
}
