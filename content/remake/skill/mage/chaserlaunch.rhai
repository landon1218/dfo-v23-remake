// Chaser Launcher: sends the oldest Chaser at whom she has just struck by hand. Fixed: 0 how long after that it works.
const USE = ["attack", "skill", "air"];

fn ready(me) {
    me.recall("struck") > 0 && me.recall("struck ago") <= me.fixed(0) && this.chasers(me).len > 0
}

fn start(me) {
    let orb = this.chasers(me)[0];
    orb.remember("launch", me.recall("struck"));
    let kind = switch orb.index {
        23003 => "FIRE", 23004 => "WATER", 23005 => "DARK", 23006 => "LIGHT", _ => "COLORESS",
    };
    me.sound("WZ_LAUNCH_" + kind);
    me.sound("LAUNCH_" + kind);
    me.done();
}
