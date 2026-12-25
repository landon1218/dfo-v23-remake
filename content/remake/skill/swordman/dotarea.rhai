// Murderous Wave: an air of murder that gnaws at enemies near and sharpens friends. Used again, it ends.
const USE = ["again"];
fn start(me) {
    if me.lingering && me.stage == 0 {
        me.stop_lingering();
        me.play("throw", 1);
        this.off = true;
        return me.last(200);
    }
    if !this.spell(me, 300) { return me.sound("SM_KILL_WAVE"); }
    me.sound("KILL_WAVE_LOOP");
    me.linger(0);
}

fn over(me) { if me.stage == 0 && this.off != true { me.enter(1); } else { me.done(); } }

fn buff_start(me) { me.scene("dotareaquake", 0, -1, 0); }

fn buff_tick(me) {
    // Dust and stones rise all around.
    if me.every(300) {
        let way = me.random(0, 6.28);
        let far = me.info(1) / 2 * me.random(0.2, 1);
        me.scene(if me.chance(30) { "dotarearock" + (me.pick(2) + 1) } else { "dotareadust" + (me.pick(5) + 1) }, far * way.cos(), far * way.sin() * 0.4, 0);
    }
    if !me.every(500) { return; }
    for foe in me.foes_round(me.info(1) / 2) { 
        if foe.z > me.fixed(0) { continue; }
        me.wound(foe, me.info(0) / 20);
        foe.scene("character/swordman/effect/animation/dotareadamage", 0, 1, foe.height / 2);
    }
    let sharp = #{ physical_critical_hit: me.info(2) / 10, magical_critical_hit: me.info(3) / 10 };
    me.boost("murderous wave", 1000, sharp);
    for friend in me.friends_round(me.info(1) / 2) { friend.boost("murderous wave", 1000, sharp); }
}
