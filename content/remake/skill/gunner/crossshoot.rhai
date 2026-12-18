// Crossmore: fires a wide close-range claymore blast (22253) ahead of the Spitfire.
// Columns: 0 percent, 1 hit stun %. Fixed: 0 post delay (600). Gunner etc motion 35 (CrossShoot.ani).
fn start(me) {
    me.play("etc", 35);
    me.stop();
    me.make(22253, 55, 0, 50, #{ percent: me.info(0), stun: me.info(1) / 100.0 });
    me.slide(-120, 400);
}
