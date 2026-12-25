// Jack Spike / Marilyn Rose: upward kick that launches enemies into the air.
// Columns: 0 percent, 1 atk speed %, 2 lift. Gunner etc motion 11, etc attack 1.
fn start(me) {
    me.play("etc", 11);
    me.haste(1 + me.info(1) / 100);
    me.effect(this.own(me, "aerialkneekick", "ataerialkneekick"), 1);
    me.strike(1);
    me.percent(me.info(0));
    me.raise(me.info(2));
    this.voice(me, "GN_JACKSPIKE_01", "FG_MROSE_01");
}
