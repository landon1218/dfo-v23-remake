// C4 Remote Control: sticks a charge (22244) to someone; whoever carries one is slower. Holding the key sets them all off.
// Columns: 0 power, 1 size, 2 and 3 how much slower they move and attack (0.1%). Fixed: 0 rest after that, 1 how long they
// stay, 2 and 3 how many there can be at all and on one, 4 to 6 how much of the slowness named ones, bosses and human ones
// get (%), 7 time to set them off.
// Motions 47 (setting them off) and 48 (throwing one), attack 6.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 48);
        me.effect("c4remote/throw", 1);
        me.strike(6);
        this.stuck = false;
        this.had = !me.made(22244).is_empty();
        return;
    }
    me.disarm();
    me.play("etc", 47);
    me.within(max(100, me.fixed(7)));
    me.stop();
    this.voice(me, "GN_C4_FIRE", "FG_C4_FIRE");
    this.sent = false;
    me.last(me.fixed(7) + me.fixed(0));
}

fn hit(me, foe) {
    if me.stage != 0 || this.stuck { return; }
    let bombs = me.made(22244);
    let on = bombs.filter(|b| b.recall("on") == foe.id).len;
    if on >= me.fixed(3) { return; }
    // The oldest goes for the newest.
    if bombs.len >= me.fixed(2) { bombs[0].fade(0); }
    this.stuck = true;
    me.sound("C4_READY");
    me.scene("c4remote/hit", (foe.x - me.x) * me.ahead, foe.y - me.y, 60);
    me.make(22244, (foe.x - me.x) * me.ahead, foe.y - me.y + 1, foe.z + 50, #{
        on: foe,
        power: me.info(0), size: me.info(1),
        slower: me.info(2), weaker: me.info(3),
        life: me.fixed(1),
        less: [100, 100, me.fixed(4), me.fixed(5)][max(0, min(3, foe.rank))] / 100.0,
    });
}

fn tick(me) {
    if me.stage == 0 {
        if me.age >= 200 && me.holds("skill") && this.had { me.enter(1); }
        return;
    }
    if this.sent || me.age < me.fixed(7) { return; }
    this.sent = true;
    for b in me.made(22244) { b.remember("boom", 1); }
}

fn over(me) { me.done(); }
