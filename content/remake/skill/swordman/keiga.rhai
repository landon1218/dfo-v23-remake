// Afterimage of Keiga: the next blows do less, and some miss.
fn start(me) {
    if !this.spell(me, me.fixed(0)) { return me.sound("SM_KEIGA"); }
    me.sound("KEIGA_SUMMON");
    me.linger(me.info(3));
}

fn over(me) { this.after_spell(me); }

fn buff_start(me) {
    this.blows = 0;
    this.show(me, "appear");
    me.boost("keiga", me.info(3), #{ physical_cut: me.info(0), magical_cut: me.info(1), evasion: me.info(2) });
}

// The ghost and its veil: 1 and 2 behind him, 3 and 4 before him.
fn show(me, what) { for n in 1..=4 { me.effect("keiga/" + what + n, if n <= 2 { n - 3 } else { n - 2 }); } }

fn buff_tick(me) {
    if me.after(1080) { for n in 1..=4 { me.wear("keiga/loop" + n, if n <= 2 { n - 3 } else { n - 2 }); } }
}

fn buff_hurt(me, foe, amount) {
    me.sound("KEIGA_ATK");
    me.tint([255, 255, 255, 120], 80, 250);
    this.show(me, "break");
    this.blows += 1;
    if this.blows >= me.info(4) { me.stop_lingering(); }
}

fn buff_end(me) {
    me.unboost("keiga");
    for n in 1..=4 { me.drop("keiga/loop" + n); }
    if this.blows < me.info(4) { this.show(me, "disappear"); }
    me.sound("KEIGA_OUT");
}
