// Magic Missile: a bolt thrown from one hand, level or slanting up or down by the keys. Keeping the key down through
// the casting makes it stronger and fly longer. Columns: 0-1 percent plain and full, 2-3 flight time, 4-5 damage on top.
// Fixed: 0 rest after, 1 the slant with forward held and 2 without (degrees), 3 time to gather fully, 4-5 how well it
// goes through enemies plain and full. Befriend Florae makes it bigger. Source: state 0xa of the Mage's skill code,
// skill 0xb (client 006f3e90's starter).
fn start(me) {
    if !this.cast(me, 0, 3, me.fixed(3), 0, me.fixed(0)) {
        me.sound("R_WZ_MAGIC_MISSILE_READY");
        return;
    }
    me.effect("onehandthrow1", 1);
    me.effect("onehandthrow2", 1);
    let slant = if me.holds("forward") { me.fixed(1) } else { me.fixed(2) };
    let way = this.aim(me);
    let size = if me.level_of("friendlyfluorescent") > 0 { me.info_of("friendlyfluorescent", 8) } else { 100 };
    me.make(23007, 44, 0, 60, #{
        percent: this.by_charge(me, 0, 1), plus: this.by_charge(me, 4, 5), flight: this.by_charge(me, 2, 3),
        angle: slant * way, pierce: if this.charge >= 1000 { me.fixed(5) } else { me.fixed(4) }, size: size,
    });
    me.sound("R_WZ_MAGIC_MISSILE");
    me.sound("MAGIC_MISSILE");
}

fn tick(me) { this.gather(me); }

fn over(me) { this.after_cast(me); }
