// Spiritual Sacrifice: upon suffering a lethal blow, restores HP and MP of nearby allies.
// Columns: 0 heal duration ms, 1 HP heal, 2 MP heal. Fixed: 0 range diameter. Code: 00712390 case 5.
fn buff_hurt(me, foe, amount) {
    if me.hp > amount { return; }
    me.effect("sacrificeofsoulcast", 1);
    for friend in me.friends(me.fixed(0) / 2, me.fixed(0) / 2, me.fixed(0) / 4) {
        friend.heal(me.info(1));
        friend.restore(me.info(2));
        friend.effect("sacrificeofsoulbuff", 1);
    }
}
