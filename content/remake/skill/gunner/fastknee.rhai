// Mach Kick / Needle Sobat: lightning-fast kick that stuns and knocks back; cancels from Windmill (Triple Clutch)
// and unlocks fast Rising Shot on hit.
// Columns: 0 power+, 1 atk speed %, 2 stun chance (0.1%), 3 stun lv, 4 stun ms, 5 knockback %, 6 percent.
// Gunner etc motion 14, etc attack 3.
const USE = ["attack", "skill"];

fn start(me) {
    let pct = me.info(6);
    if me.recall("in windmill") > 0 && me.level_of("tripleclutch") > 0 {
        pct = pct * (100 + me.info_of("tripleclutch", 0)) / 100;
    }
    me.play("etc", 14);
    me.haste(1 + me.info(1) / 100);
    me.effect(this.own(me, "fastknee", "atfastknee"), 1);
    me.strike(3);
    me.percent(pct);
    me.plus(me.info(0));
    me.status("stun", [me.info(2) / 10, me.info(3), me.info(4)]);
    me.remember("after fastknee", 1);
    this.voice(me, "GN_MACH_01", "FG_NSOBAT_01");
}
