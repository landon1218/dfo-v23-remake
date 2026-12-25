// G-35L Flash Bang: like the G-14 Buster, with shock grenades (22220) that electrocute.
// Columns: 0 power, 1 how wide, 2-5 lightning (chance 0.1%, level, ms, damage). Fixed as there.
const USE = ["air"];

fn start(me) {
    this.grenade(me, "gren_light", 22220, ["GN_FLASH_READY", "FG_FLASHER_READY"], "grenade/reloadlight", #{
        power: me.info(0),
        lightning: [me.info(2) / 10, me.info(3), me.info(4), me.info(5)],
    });
}

fn over(me) { this.grenade_over(me); }
