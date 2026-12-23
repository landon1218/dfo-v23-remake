// The Minister of Light (50010): a thunderbolt of his own (30074) comes down on some of those he strikes. How often is a guess.
fn buff_hit(me, foe) {
    if me.chance(35) { me.make(30074, (foe.x - me.x) * me.ahead, foe.y - me.y, 0); }
}
