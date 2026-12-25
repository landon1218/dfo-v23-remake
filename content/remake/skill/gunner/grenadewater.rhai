// G-18C Freeze Grenade: like the G-14 Buster, with grenades (22221) that freeze.
// Columns: 0 power, 1 how wide, 2-4 freeze (chance 0.1%, level, ms). Fixed as there.
const USE = ["air"];

fn start(me) {
    this.grenade(me, "gren_water", 22221, ["GN_FREEZE_READY", "FG_FREEZER_READY"], "grenade/reloadwater", #{
        power: me.info(0),
        freeze: [me.info(2) / 10, me.info(3), me.info(4)],
    });
}

fn over(me) { this.grenade_over(me); }
