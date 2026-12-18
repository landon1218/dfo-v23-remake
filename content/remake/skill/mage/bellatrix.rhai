// Teana Transformation (Bellatrix Awakening): transforms into Teana with huge defense, attack/move speed, jump,
// and Teana Chasers (23037) + Swing Explosion (23024) on hits.
// Columns: 0 duration, 1 HP, 2 def+, 3 atk speed+, 4 move speed+, 5 jump+, 11 chaser power, 15 swing blast power.
fn start(me) {
    if me.stage == 0 {
        me.play("etc", 18);
        me.stop();
        me.invincible(1200);
        me.effect("bellatrix/changecast", 1);
        me.effect("bellatrix/floor1", -1);
        me.sound("WZ_TEANA");
        return;
    }
    me.play("etc", 19);
    me.effect("bellatrix/changeup1", 1);
    me.effect("bellatrix/changeupflash1", 1);
    me.shake(10, 350);
    me.linger(me.info(0));
}

fn buff_start(me) {
    me.boost("bellatrix", me.info(0), #{
        equipment_physical_defense: me.info(2),
        attack_speed: me.info(3),
        move_speed: me.info(4),
        jump_power: me.info(5),
    });
    me.wear("bellatrix/floorring", -1);
}

fn buff_hit(me, foe) {
    if me.made(23037).len < 7 {
        me.make(23037, -30, 0, 75, #{ kind: 5, life: me.fixed(4), power: me.info(11), slot: me.made(23037).len });
    }
    if me.chance(25) {
        let dx = (foe.x - me.x) * me.ahead;
        let dy = foe.y - me.y;
        me.make(23024, dx, dy, 20, #{ power: me.info(15) });
    }
}

fn buff_end(me) {
    me.unboost("bellatrix");
    me.drop("bellatrix/floorring");
    me.effect("bellatrix/returnflash", 1);
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}
