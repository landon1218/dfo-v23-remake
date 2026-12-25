// Last Fighting Will: when HP drops below 25%, summons a Fighting Spirit robot (60019) that boosts party & robots'
// strength and intelligence.
// Columns: 0 robot lv, 1 duration, 2 range diameter, 3 str+, 4 int+. Fixed: 0 HP threshold % (25).
fn buff_hurt(me, foe, amount) {
    if me.hp <= me.hp_max * me.fixed(0) / 100.0 && me.made(60019).len == 0 {
        me.sound("FINALSPIRIT");
        me.summon(60019, me.info(0), 25, 0, me.info(1));
        for friend in this.party_near(me, me.info(2)) {
            friend.boost("lastfightingspirit", me.info(1), #{ strength: me.info(3), intelligence: me.info(4) });
        }
    }
}
