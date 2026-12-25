// Special Forces 'Black Rose': four women with guns (22230 to 22233) come to his side for a while. While he still holds his
// guns out they all fire at once, twice as fast.
// Columns: 0 how long, 1 to 4 power of the shotgun, the two rifles and the grenades, 5 how wide a grenade bursts, 6 to 8
// stun of the shotgun (chance 0.1%, level, ms). Fixed: 0 and 1 rest before and after, from 2 on in threes for each of the
// four: how many shots, ms between two attacks, how much faster together (%); 14 and 15 how far he may go before they
// follow and how near they come, 16 for how long they fire together.
// Motion 60 ends in a frame that is as long as they do that.
fn start(me) {
    me.play("etc", 60);
    me.stop();
    me.effect("blackrose/cast1", 1);
    me.effect("blackrose/cast2", 1);
    me.sound("GN_BLACKROSE");
    me.sound("BL_THROW_ROSE");
    this.called = false;
    me.remember("rose_fire", 0);
}

fn tick(me) {
    if !this.called && me.age >= me.fixed(0) {
        this.called = true;
        me.scene("character/gunner/effect/animation/blackrose/rose1", 60, 0, 40);
        me.scene("character/gunner/effect/animation/blackrose/roseeffect1", 60, 0, 40);
        for old in 22230..=22233 { for one in me.made(old) { one.fade(0); } }
        for n in 0..4 {
            me.make(22230 + n, -30 - 32 * n, [-14, 14, -26, 26][n], 0, #{
                n: n,
                life: me.info(0),
                hits: me.info(1 + n),
                count: me.fixed(2 + 3 * n),
                gap: me.fixed(3 + 3 * n),
                faster: 1 + me.fixed(4 + 3 * n) / 100.0,
                far: me.fixed(14), near: me.fixed(15),
                wide: me.info(5),
                stun: [me.info(6) / 10, me.info(7), me.info(8)],
            });
        }
    }
    let together = me.frame + 1 >= me.frames;
    if together && me.recall("rose_fire") == 0 {
        me.effect("blackrose/blast1", 1);
        me.effect("blackrose/blast2", 1);
        me.sound("BL_CONCENTRIC_FIRE");
        me.remember("rose_fire", 1);
    }
}

fn leave(me) { me.remember("rose_fire", 0); }
