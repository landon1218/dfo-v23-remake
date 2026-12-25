// Blazing Bullet: the next bullets are of fire and burst where they strike (22213).
// Columns: 0 how many, 1 the burst's percent, 2 by how many percent it harms plants, insects and buildings more.
// Fixed: 0 rest after.
fn start(me) {
    if !this.spell(me, max(100, me.fixed(0))) { return this.voice(me, "GN_FLAMESHOT", "FG_FSHOT"); }
    me.sound("BUFF_FLAMESHOT");
    this.load(me, 1);
}

fn over(me) { this.after_spell(me); }
