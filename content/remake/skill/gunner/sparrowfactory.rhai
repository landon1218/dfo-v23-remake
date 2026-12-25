// Sparrow Factory: puts up a factory (22255) that sends out Sparrows (60025), small machines that fly after enemies and
// shoot, and that blow up in the end.
// Columns: 0 how long, 1 how much it withstands, 2 level of the Sparrows, 3 percent of their shots, 4 of their bursts, 5 of
// its own. Fixed: 0 rest after, 1 ms between two of them, 2 how many at a time, 3 and 4 how far they see and follow, 5 ms
// between attacks, 6 double shots in each, 7 size of their bursts, 8 how many of them burst.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return this.voice(me, "GN_SPARROW_FACTORY", "FG_SPARROW_FACTORY"); }
    me.play("etc", 34);
    for old in me.made(22255) { old.fade(0); }
    me.make(22255, 80, 0, 0, #{
        life: me.info(0),
        hp: me.info(1),
        lv: me.info(2),
        blast: me.info(5),
        gap: me.fixed(1),
        most: me.fixed(2),
        most_blasts: me.fixed(8),
    });
}

fn over(me) { this.after_spell(me); }
