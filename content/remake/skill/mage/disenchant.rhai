// Disenchant: takes the enemies around her what strengthens them. Columns: 0 how wide, 1 how many of such things each
// one loses. Fixed: 0 rest after. Source: state 0xa of the Mage's skill code, skill 0x1c; the pictures are drawn for 530
// px across.
fn start(me) {
    if !this.cast(me, 2, 4, 0, 0, me.fixed(0)) {
        me.effect("disenchantcast1", 1);
        me.effect("disenchantcast2", 1);
        return;
    }
    me.sound("WZ_DISENCHANT");
    me.sound("DISENCHANT");
    for n in 1..=4 { me.effect("disenchantarea" + n, if n < 3 { -1 } else { 1 }, 0, 0, me.info(0) * 0.0018867925); }
    for foe in me.foes_round(me.info(0) / 2) { foe.unbless(me.info(1)); }
}

fn tick(me) { this.gather(me); }

fn over(me) { this.after_cast(me); }
