// Mark the Target!: a ball of paint (23018) that marks an enemy, up to three times over. The mark hurts it again and again, and
// what she has summoned goes for it and hits harder as long. Marking another one ends the old marks.
// Columns: 0 how long, 1 time between two pains, 2 and 6 percent and flat damage of them, 3 and 7 the same of what the
// summons do more, 4 how far from it they come, 5 how long the ball flies. Fixed: 0 rest after, 1 most marks.
fn start(me) {
    if !this.cast(me, 0, 4, 0, 0, me.fixed(0)) { return me.sound("WZ_CATCH_HIM"); }
    me.sound("THROW_STONE");
    me.make(23018, 40, 0, 60, #{
        flies: me.info(5), ms: me.info(0), gap: me.info(1), worth: me.info(2), flat: me.info(6), more: me.info(3),
        wide: me.info(4), most: me.fixed(1),
    });
}

fn over(me) { this.after_cast(me); }
