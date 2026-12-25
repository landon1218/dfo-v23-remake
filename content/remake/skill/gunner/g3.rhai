// G-3 Raptor: the machine of G-1 goes off above enemies (22252) and burns them with a beam straight down.
// Columns: 0 percent, 1 how much it withstands (not in use here), 2 and 3 how much stronger G-1 and G-2 are. Fixed: 0 rest
// after, 1 ms between blows, 2 how much longer for turning, 4 how wide around it looks for someone.
// How many there are is a guess.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return this.voice(me, "GN_G3", "FG_G3"); }
    me.sound("GN_GTRANSFORM");
    let stronger = (100 + me.info_of("g1", 4) + me.info_of("g2", 3)) / 100.0;
    let life = this.machine_left(me);
    life = if life > 0 { life + me.fixed(2) } else if me.level_of("g1") > 0 { me.info_of("g1", 1) } else { 30000 };
    for i in 0..2 {
        me.make(22252, (i - 0.5) * 60, 0, 110, #{
            part: me.info(0) * stronger,
            life: life,
            gap: max(250, me.fixed(1)),
            range: me.fixed(4) / 2,
            slot: i,
        });
    }
}

fn over(me) { this.after_spell(me); }
