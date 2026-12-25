// Lava Potion No. 9: a flask (23046) that breaks ahead of her and leaves a pool of lava (23044), or blows up (23045) if the
// brew is a failure.
// Columns: 0 how long, 1 power of the pool, 2 of the explosion, 3 size of a great success in percent, 4-10 the burning of
// the explosion, 11-13 speed, jumping and fire resistance less in the pool. Fixed: 6 rest after, 7 time between two
// strokes of the pool, 8 size of a success.
fn start(me) {
    if !this.cast(me, 0, 0, 0, 0, me.fixed(6)) {
        let roll = this.witch_roll(me, "friendlyjol");
        this.roll = roll;
        me.effect("lavapotion/" + if roll == 0 { "fail1" } else { "great1" }, 1);
        me.effect("lavapotion/" + if roll == 0 { "fail2" } else { "great2" }, 1);
        return me.sound("WZ_LAVA_POTION");
    }
    me.sound("THROW_STONE");
    this.outcome(me, this.roll);
    let life = me.info(0);
    if me.level_of("friendlyjol") > 0 { life += me.info_of("friendlyjol", 6); }
    me.make(23046, 0, 0, 0, #{
        roll: this.roll, life: life, lava: me.info(1), blast: me.info(2), gap: me.fixed(7),
        wide: if this.roll == 2 { me.info(3) } else { me.fixed(8) },
        burn: [me.info(4) / 10, me.info(5), me.info(6), me.info(7)], less: [me.info(11), me.info(12), me.info(13)],
    });
}

fn over(me) { this.after_cast(me); }
