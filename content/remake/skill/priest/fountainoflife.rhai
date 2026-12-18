// Fountain of Life: grants HP regeneration and saves from lethal blows with invincibility and healing.
// Columns: 0 duration ms, 1 HP regen (x0.6 per minute), 2 rebirth HP heal. Fixed: 0 range, 1 rest, 2 rebirth invincibility ms.
// Code: 00712390 state 0xa skill 0x15.
fn start(me) {
    if !this.spell(me, me.fixed(1)) {
        me.wear("fountainoflife/cast", 1);
        me.sound("R_PR_HEART");
        me.sound("FOL_GET");
        return;
    }
    me.drop("fountainoflife/cast");
    me.sound("FOL_OUT_01");
    me.cool();
    me.linger(me.info(0));
    for friend in this.party_near(me, me.fixed(0)) {
        friend.boost("fountainoflife", me.info(0), #{ hp_regen_speed: me.info(1) * 0.6 });
        friend.effect("fountainoflife/target", 1);
    }
}

fn buff_hurt(me, foe, amount) {
    if me.hp <= amount {
        me.heal(me.info(2));
        me.invincible(me.fixed(2));
        me.effect("fountainoflife/rebirth", 1);
        me.stop_lingering();
    }
}

fn over(me) { this.after_spell(me); }
fn leave(me) { me.drop("fountainoflife/cast"); }
