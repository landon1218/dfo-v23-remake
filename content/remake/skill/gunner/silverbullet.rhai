// Silver Bullet: the next bullets are of light. Columns: 0 how many, 1 by how many percent they are stronger, 2 and by how
// many more against the undead, demons and spirits. Fixed: 0 rest after.
fn start(me) {
    if !this.spell(me, max(100, me.fixed(0))) { return this.voice(me, "GN_SILVERSHOT", "FG_SSHOT"); }
    me.sound("BUFF_SILVERSHOT");
    this.load(me, 3);
}

fn over(me) { this.after_spell(me); }
