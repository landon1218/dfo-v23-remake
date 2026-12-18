// Florae Collider: installs a collider (23054) that locks enemies in a high-voltage electric field and explodes (23055).
// Columns: 0 duration, 1 HP, 2 fail power, 3 ok power, 4 great power, 5 final blast, 6-9 great lightning.
// Fixed: 6 hit gap (500), 12 targeting diameter (550), 18 post invincibility (600).
// Mage etc motions 43 (cast), 44 (appear), 45 (run).
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 43);
        me.stop();
        let ms = me.casting_ms / me.cast_speed;
        me.casting(ms);
        me.last(ms);
        return;
    }
    let roll = this.witch_roll(me, "friendlyfluorescent");
    me.play("etc", 45);
    me.armor("super");
    me.last(min(me.info(0), 6000));
    me.make(23054, me.tuned("fc x offset"), 0, 0, #{
        roll: roll,
        life: min(me.info(0), 6000),
        power: me.info(2 + roll),
        blast: me.info(5),
        gap: me.fixed(6),
        radius: me.fixed(12) / 2,
        lightning: if roll == 2 { [me.info(6) / 10, me.info(7), me.info(8), me.info(9)] } else { () },
    });
}

fn over(me) {
    if me.stage == 0 {
        me.enter(1);
    } else {
        me.invincible(me.fixed(18));
        me.done();
    }
}
