// Windmill / Topspin Kick: spinning kick hitting surrounding enemies twice per spin.
// Rising Windmill lets one begin it just before getting up, and out of a slide that has struck someone.
// Mach Kick (Triple Clutch) and Air Raid can follow it.
// Columns: 0 flat power, 1 spins, 2 atk speed %, 3 percent. Gunner etc motion 9 (roll) / 10 (stand), etc attack 0.
const USE = ["attack", "lying"];

fn ready(me) {
    let rising = me.level_of("risingwindmill") > 0;
    if me.doing("lying") { return rising && me.rises_in <= me.fixed_of("risingwindmill", 0); }
    if me.doing("dash attack") { return rising && me.struck > 0; }
    !me.doing("attack") || me.level_of("cancelwindmill") > 0
}

fn start(me) {
    me.play("etc", 9);
    me.haste(1 + me.info(2) / 100);
    me.effect("windmilldodge" + this.own(me, "", "at"), 1);
    for n in 1..=3 { me.effect("windmilldust" + n, 1); }
    me.strike(0);
    me.power(me.info(0));
    me.percent(me.info(3));
    me.remember("in windmill", 1);
    this.second = false;
    this.voice(me, "GN_WINDMILL_01", "FG_TOPSPIN_01");
}

fn frame(me, n) {
    if !this.second && n >= 4 {
        this.second = true;
        me.again();
    }
}

fn leave(me) { me.remember("in windmill", 0); }
