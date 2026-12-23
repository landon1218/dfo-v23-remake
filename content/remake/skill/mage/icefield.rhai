// Arctic Burst: a circle of ice in front of her out of which spikes come again and again while she goes on casting;
// pressing keys quickly makes it up to half as fast again, and the jump key ends it. Columns: 0-1 percent plain and
// full, 2-3 how wide, 4 slower moves in 0.1% when fully gathered. Fixed: 0 how long the circle takes to appear, 1-2
// casting and rest of each strike, 3 time to gather fully, 4 how far ahead, 5 strikes, 6 how high it slows, 7-8 how
// many presses a second make it fastest, and how fast in percent. Source: state 0xa, skill 0x3b.
fn start(me) {
    if me.stage == 0 {
        this.cast(me, 1, 1, me.fixed(3), 0, 0);
        me.sound("WZ_ARCTICF_011");
        return;
    }
    if me.stage == 1 {
        this.cast(me, 1, 1, 0, 0, 600000);
        this.strikes = me.fixed(5);
        this.waits = me.fixed(0);
        this.pace = 0.0;
        this.eb_mark(me, 1);
        this.cool_spell(me, "icefield");
        me.effect("icefieldblast", 1);
        me.make(23027, me.fixed(4), 0, 0, #{
            percent: this.mastered(me, "icefield", 1, this.by_charge(me, 0, 1)), wide: this.by_charge(me, 2, 3),
            slow: if this.charge >= 1000 { me.info(4) } else { 0 },
        });
        this.voice(me, "WZ_ARCTICF_012", 1000);
        return;
    }
    me.last(me.fixed(2));
}

fn tick(me) {
    this.gather(me);
    if me.stage != 1 { return; }
    if me.pressed("jump") { return me.enter(2); }
    // How many keys a second, worn down evenly over one.
    this.pace = max(0.0, this.pace - this.pace / 60);
    if me.pressed("any") { this.pace += 1; }
    let faster = 1 + (me.fixed(8) / 100 - 1) * min(1.0, this.pace / me.fixed(7));
    this.waits -= 1000.0 / 60 * faster;
    if this.waits > 0 { return; }
    for field in me.made(23027) { field.remember("strikes", field.recall("strikes") + 1); }
    if this.strikes < me.fixed(5) {
        me.play("throw", 3);
        me.sound("WZ_ARCTICF_02");
    }
    this.strikes -= 1;
    this.waits = me.fixed(1) + me.fixed(2);
    if this.strikes <= 0 { me.enter(2); }
}

fn over(me) { this.after_cast(me); }

fn leave(me) { for field in me.made(23027) { field.remember("ends", 1); } }
