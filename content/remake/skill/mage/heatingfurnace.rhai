// Raging Flame Furnace: erects a furnace (23056) that erupts flaming coals (23058) raining fire explosions (23059/23060)
// and finishes with a giant furnace explosion (23057/23061).
// Columns: 0 duration, 1 ok/fail furnace blast, 2 ok coal blast, 3 great coal blast, 4 fail coal, 5 great furnace blast.
// Fixed: 6 rest (800), 11 base coal interval (1400), 12 great coal size (150), 13 great blast size (180).
// Mage etc motions 47 (cast), 48 (jump on furnace).
const USE = ["again"];

fn start(me) {
    if me.stage == 0 {
        me.play("etc", 47);
        me.stop();
        let ms = me.casting_ms / me.cast_speed;
        me.casting(ms);
        me.last(ms);
        return;
    }
    let roll = this.witch_roll(me, "friendlyjol");
    let life = me.info(0) + if me.level_of("friendlyjol") > 0 { me.info_of("friendlyjol", 13) } else { 0 };
    me.play("etc", 48);
    me.armor("super");
    me.last(min(life, 6000));
    me.make(23056, 80, 0, 0, #{
        roll: roll,
        life: min(life, 6000),
        coal: if roll == 2 { me.info(3) } else if roll == 1 { me.info(2) } else { me.info(4) },
        blast: if roll == 2 { me.info(5) } else { me.info(1) },
        coal_size: if roll == 2 { me.fixed(12) } else { me.fixed(15) },
        blast_size: if roll == 2 { me.fixed(13) } else { me.fixed(16) },
    });
}

fn over(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}
