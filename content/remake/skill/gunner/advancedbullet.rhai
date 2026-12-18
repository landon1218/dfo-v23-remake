// Dual Flicker (Advanced Bullet): chance to fire an extra bullet on normal shots (not with Hand Cannon).
// Columns: 0 speed/range bonus (0.1%), 1 extra bullet chance (0.1%).
fn buff_hit(me, foe) {
    if me.weapon == 4 || !me.doing("attack") { return; }
    if me.chance(me.info(1) / 10) {
        me.shoot("level", #{ percent: 100 });
    }
}
