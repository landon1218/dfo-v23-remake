// What many skills need. Every program can call these.

// Spells have two parts: getting ready for the casting time, then letting go and standing for `rest` ms.
// Call this first in `start`; it is true when the spell takes effect.
fn spell(me, rest) {
    if me.stage == 0 {
        me.play("throw", 2);
        me.stop();
        let ms = me.casting_ms / me.cast_speed;
        me.within(ms);
        me.last(ms);
        me.casting(ms);
        return false;
    }
    me.play("throw", 3);
    me.last(rest);
    true
}

// Buffs take a state of their own: strength gathers about the fighter for the casting time, and at its end the buff is
// there, without a rest (state 0xe of every class, client 004de370). Use it like `spell`.
fn gather_buff(me) {
    if me.stage == 0 {
        let ms = me.casting_ms / me.cast_speed;
        me.play("buff");
        me.stop();
        me.within(ms);
        me.last(ms);
        me.casting(ms);
        me.effect("common/commoneffect/animation/buffchargeglow", 1, 0, 30);
        me.burst("common/commoneffect/particle/buffchargeparticle.ptl", 0, 0, 0);
        me.sound("MOON_CURTAIN_LIGHT");
        return false;
    }
    me.last(0);
    true
}

// What `over` does for spells.
fn after_spell(me) {
    if me.stage == 0 { me.enter(1); } else { me.done(); }
}

// An attack by its number and its strength in percent.
fn blow(me, n, percent) {
    me.strike(n);
    me.percent(percent);
}

// Wait in the first frame until the casting time is over. `cast_over` then says so once.
fn cast_first(me) {
    let ms = me.casting_ms / me.cast_speed;
    me.stop();
    me.pause();
    me.casting(ms);
    this.cast_ms = ms;
}

fn cast_over(me) {
    if this.cast_ms == () || me.age < this.cast_ms { return false; }
    this.cast_ms = ();
    me.set_frame(1);
    me.resume();
    true
}

// Pictures that go on until `undress`, which `leave` has to call.
fn dress(me, file, layer, x, y) {
    if this.worn == () { this.worn = []; }
    me.wear(file, layer, x, y);
    this.worn.push(file);
}

fn undress(me) {
    for file in this.worn ?? [] { me.drop(file); }
    this.worn = [];
}

// The four bursts that things named `...explosion` have in their `[string data]`: "none", "fire" or "light".
fn fireworks(me, element) {
    for n in 1..=4 { me.burst("passiveobject/common/particle/" + element + "explosionparticle" + n + ".ptl", 0, 0, 0); }
}

// "12%", for changes that are a share.
fn share(n) { `${n}%` }

// How many someone counts for where a skill gets stronger with every enemy: ordinary ones, champions, named, bosses.
fn counts_for(foe, champion, named, boss) {
    switch foe.rank { 1 => champion, 2 => named, 3 => boss, _ => 1 }
}

// The fighter and the friends standing within a stretch so wide, for spells that help the whole party.
fn party_near(me, wide) {
    let near = me.friends(wide / 2, wide / 2, wide / 4);
    near.insert(0, me);
    near
}
