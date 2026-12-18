// Special Forces 'Black Roses' (Spitfire Awakening): summons the 4-member Black Rose squad (22229) firing shotgun,
// dual rifle, and grenade volleys alongside the Spitfire.
// Columns: 0 duration, 1 shotgun power, 2 rifle1 power, 3 rifle2 power, 4 grenade power, 6-8 shotgun stun.
// Gunner etc motion 60 (BlackRose.ani).
fn start(me) {
    me.play("etc", 60);
    me.stop();
    me.make(22229, -40, 0, 0, #{
        life: me.info(0),
        shotgun: me.info(1),
        rifle1: me.info(2),
        rifle2: me.info(3),
        grenade: me.info(4),
        stun: [me.info(6) / 10, me.info(7), me.info(8)],
    });
}
