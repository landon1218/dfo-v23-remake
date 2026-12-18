// Chopping Hammer: slide forward and strike downward; a shockwave follows where it lands. Out of Sway it comes at once.
// Columns: 0 percent, 1 the shockwave's damage, 2 how high it throws. Fixed: 0 and 1 slide. Code: 00712390 state 0x21.
const USE = ["skill"];

fn ready(me) { !me.doing("skill") || me.using("sway") }

fn start(me) {
    me.play("etc", 20);
    me.slide(me.fixed(0), me.fixed(1));
    me.strike(18);
    me.percent(me.info(0));
    me.raise(me.info(2));
    this.shocked = false;
    this.foe = ();
    me.sound("PR_HAMMER");
    me.sound("C_HAMMER");
    me.effect("choppinghammer", 1);
}

fn frame(me, n) {
    if n == 2 && !this.shocked {
        this.shocked = true;
        // Whoever the hammer struck is spared by its shockwave (object code 005d3030, 005d30c0).
        let given = #{ power: me.info(1) };
        if this.foe != () { given.spare = this.foe; }
        me.make(24006, 60, 0, 0, given);
    }
}

fn hit(me, foe) { if this.foe == () { this.foe = foe; } }
