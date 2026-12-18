// Painful Rapture: sacrifices HP to restore MP (only if remaining HP exceeds the cost).
// Columns: 0 HP cost, 1 MP restored. Fixed: 0 rest after, 1 restore time ms. Code: 00712390 state 0xa skill 10.
fn start(me) {
    if !this.spell(me, me.fixed(0)) {
        me.wear("changehptomp/cast1", 2);
        me.wear("changehptomp/cast2", 1);
        me.wear("changehptomp/cast3", 1);
        me.sound("PR_PAIN");
        me.sound("POPAIN_GET");
        return;
    }
    me.drop("changehptomp/cast1");
    me.drop("changehptomp/cast2");
    me.drop("changehptomp/cast3");
    me.effect("changehptomp/blast1", 1);
    me.effect("changehptomp/blast2", -1);
    me.effect("changehptomp/blast3", -1);
    me.effect("changehptomp/blast4", 2);
    me.sound("POPAIN");
    if me.hp > me.info(0) {
        me.bleed(me.info(0));
        me.restore(me.info(1));
    }
}

fn over(me) { this.after_spell(me); }
fn leave(me) {
    me.drop("changehptomp/cast1");
    me.drop("changehptomp/cast2");
    me.drop("changehptomp/cast3");
}
