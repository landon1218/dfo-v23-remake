// Stat Boost, for members of a guild.
fn passive(me) {
    me.gift(#{ strength: me.info(0), vitality: me.info(1), intelligence: me.info(2), spirit: me.info(3) });
}
