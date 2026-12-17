// Afterimage of Keiga: the next blows do less, and some miss.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("SM_KEIGA"); }
    me.linger(me.info(3));
}

fn over(me) { this.after_spell(me); }

fn buff_start(me) {
    this.blows = 0;
    me.boost("keiga", me.info(3), #{ physical_cut: me.info(0), magical_cut: me.info(1), evasion: me.info(2) });
}

fn buff_hurt(me, foe, amount) {
    me.sound("KEIGA_ATK");
    me.tint([255, 255, 255, 120], 80, 250);
    this.blows += 1;
    if this.blows >= me.info(4) { me.stop_lingering(); }
}

fn buff_end(me) { me.unboost("keiga"); }
