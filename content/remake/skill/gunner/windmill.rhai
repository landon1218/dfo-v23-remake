// Windmill / Topspin Kick: spinning kick hitting surrounding enemies twice per spin.
// With Rising Windmill, can also be used while lying down. Can cancel into Mach Kick (Triple Clutch) or Air Raid.
// Columns: 0 flat power, 1 spins, 2 atk speed %, 3 percent. Gunner etc motion 9 (roll) / 10 (stand), etc attack 0.
const USE = ["attack", "jump when down"];

fn start(me) {
    me.play("etc", 9);
    me.haste(1 + me.info(2) / 100);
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
