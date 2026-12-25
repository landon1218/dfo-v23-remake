// G-1 Corona: a machine that flies with him (22247) and shoots (22248). It, G-2 and G-3 are one machine that turns from the
// one into the other, which makes it last a little longer; each is stronger for what the others are learned.
// Columns: 0 percent, 1 how long, 2 hit stop %, 3 and 4 how much stronger G-2 and G-3 are, 5 mana for turning into it.
// Fixed: 0 rest after, 2 how much longer for turning, 3 time between turnings, 4 ms between shots, 7 size of the burst.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return this.voice(me, "GN_G1", "FG_G1"); }
    let stronger = 100 + me.info_of("g2", 2) + me.info_of("g3", 2);
    let life = this.machine_left(me);
    // Its full time without one, or that of the old one if it turns.
    life = if life > 0 { min(me.info(1), life + me.fixed(2)) } else { me.info(1) };
    me.make(22247, -25, 0, 95, #{
        part: me.info(0) * stronger / 100.0,
        life: life,
        stop: me.info(2),
        gap: max(300, me.fixed(4)),
        blast_size: me.fixed(7),
    });
}

fn over(me) { this.after_spell(me); }
