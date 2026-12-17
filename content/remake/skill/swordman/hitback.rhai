// Flip Side Counter: sometimes strikes back at whoever hits from behind.
const USE = ["hurt", "attack", "skill"];

fn buff_hurt(me, foe, amount) {
    let behind = (foe.x < me.x) != me.left;
    if behind && !me.in_air && !foe.is_object && me.chance(me.info(0)) { me.perform(); }
}

fn start(me) {
    me.turn_round();
    me.play("etc", 2);
    me.strike(1);
    me.percent(me.info(1));
    me.hit_sound(2);
    me.stop();
    me.weapon_sound(0);
    me.sound("SM_HITBACK");
}
