// Lightning Dance: she darts from enemy to enemy faster than the eye, striking each, untouchable meanwhile.
// Columns: 0 darts (one more blow for the first), 1 percent. Fixed: 0 how far she darts, 1 highest she reaches,
// 2 untouchable after.
fn start(me) {
    if me.stage == 0 { this.darts = 0; me.sound("FT_LIGHTNING_DANCE"); }
    me.invincible(60000);
    let odd = this.darts % 2 == 1;
    me.play("etc", if odd { 3 } else { 3 });
    me.strike(19);
    me.percent(me.info(1));
    me.effect(if odd { "lightningdancekick2" } else { "lightningdancekick1" }, 1);
    me.sound("R_FT_KICK_LOW");
    let foe = this.next(me);
    if foe != () {
        let side = if me.random(0, 1) < 0.5 { -64 } else { 64 };
        me.scene("lightningdancemove" + (this.darts % 4 + 1), 0, 0, 0);
        me.shift_to(foe.x + side, foe.y);
        me.face(foe);
        me.set_height(min(foe.z, me.fixed(1)));
        // The kick begins halfway, as the original does after each dart, and the next dart follows in 30 to 60 ms
        // (less as blows get faster) after the blow.
        if this.darts > 0 {
            me.set_frame(2);
            me.last(me.ms_until(3) - me.ms_until(2) + me.random(30, 60) / me.attack_speed);
        }
    }
    this.darts += 1;
}

fn next(me) {
    let far = me.fixed(0);
    let high = me.fixed(1);
    let near = [];
    for foe in me.foes(far, far, far / 3) { if foe.z <= high { near.push(foe); } }
    if near.len == 0 { return (); }
    near[this.darts % near.len]
}

fn hit(me, foe) { foe.effect("character/fighter/effect/animation/lightningdancehit" + (this.darts % 3 + 1), 1); }

fn over(me) {
    if this.darts <= me.info(0) && this.next(me) != () { me.enter(1); } else { me.done(); }
}

fn leave(me) {
    me.invincible(me.fixed(2));
    me.effect("lightningdanceapply", 1);
}
