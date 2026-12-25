// G-14 Buster: puts grenades on the belt, then throws one (22219) at each further use, in the air as well.
// Columns: 0 power, 1 how wide it bursts. Fixed: 0 how many, 2 rest after a throw, 3 fuse, 5 and 7 time between throws on
// the ground and in the air, 8 how far a throw in the air lifts him.
const USE = ["air"];

fn start(me) {
    this.grenade(me, "gren_none", 22219, ["GN_BURST_READY", "FG_BURSTER_READY"], "grenade/reloadnone", #{ power: me.info(0) });
}

fn over(me) { this.grenade_over(me); }
