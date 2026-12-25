// Second Uppercut: out of the attack from a run, an uppercut that steps in and throws the enemy up.
// Columns: 0 percent, 1 how high it throws. Fixed: 0 and 1 slide. Code: 00712390 state 0x1e.
const USE = ["attack", "not standing"];

fn ready(me) { me.doing("dash attack") }

fn start(me) {
    me.play("etc", 15);
    me.strike(10);
    me.percent(me.info(0));
    me.raise(me.info(1));
    me.slide(me.fixed(0), me.fixed(1));
    me.sound("PR_SE_UPPER");
    me.sound("SUPPER_01");
}
