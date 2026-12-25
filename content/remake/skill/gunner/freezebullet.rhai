// Freezing Bullet: the next bullets are of water and may freeze.
// Columns: 0 how many, 1 and 2 level and chance (0.1%) of freezing, 3 by how many percent they are stronger, 4 how long
// it freezes, 5 by how many percent they harm people and beasts more. Fixed: 0 rest after.
fn start(me) {
    if !this.spell(me, max(100, me.fixed(0))) { return this.voice(me, "GN_ICESHOT", "FG_ISHOT"); }
    me.sound("BUFF_ICESHOT");
    this.load(me, 2);
}

fn over(me) { this.after_spell(me); }
