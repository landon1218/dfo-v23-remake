// Tombstone: for a while, gravestones fall all around.
fn start(me) {
    if me.stage == 0 { me.sound("SM_STONE_SHOWER"); }
    if !this.spell(me, me.info(1)) { return; }
    this.every = 1000 / me.info(2);
    me.armor("super");
}

fn tick(me) {
    if me.stage != 1 || !me.every(this.every) { return; }
    let reach = me.info(0);
    let way = me.random(0, 6.28);
    let far = reach * me.random(0, 1).sqrt();
    me.make(20015, far * way.cos(), far * way.sin() * 0.4, 0, #{
        power: me.info(3), curse: [me.info(5) / 10, me.info(4), me.info(6), me.info(7), me.info(7), me.info(7), me.info(7)],
    });
}

fn over(me) { this.after_spell(me); }
