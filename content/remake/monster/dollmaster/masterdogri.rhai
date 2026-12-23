// Master Dogri (40), a puppeteer (see `puppeteer`) whose strings also catch the players. `[int data]`: for how long (7);
// below which shares of his health and how often he then pulls another way (8 to 13); the chance and the strength of the
// confusion (14, 15); how much health he takes each second (16). That everyone in the room is caught is a guess.
fn buff_tick(me) {
    if me.attack_number != 2 {
        this.free(me);
        let step = this.pulled ?? 0;
        if step < 3 && me.hp < me.hp_max * me.number(8 + step * 2) / 100 {
            if me.attack(2) { this.pulled = step + 1; this.span = me.number(9 + step * 2); this.ms = 0.0; }
            return;
        }
        this.puppeteer(me, 2, ());
        return;
    }
    if this.dolls == () {
        this.dolls = [];
        me.speak(0);
        me.wear(6, 1);
        me.armor("super");
        for foe in me.foes_round(2000) {
            if !me.chance(me.number(14)) { continue; }
            me.afflict(foe, "confuse", [100, me.char_level + me.number(15), me.number(7)]);
            this.dolls.push(foe);
        }
    }
    let before = this.ms;
    this.ms += 1000.0 / 60;
    if (this.ms / this.span).floor() > (before / this.span).floor() || before == 0.0 { this.way = [me.random(-1, 1), me.random(-0.4, 0.4)]; }
    for doll in this.dolls {
        if !doll.alive { continue; }
        me.pull(doll, this.way[0] * 90, this.way[1] * 60, 60);
        if (this.ms / 1000).floor() > (before / 1000).floor() { me.wound(doll, me.number(16)); }
    }
    if this.ms >= me.number(7) { this.free(me); me.done(); }
}

fn free(me) {
    if this.dolls == () { return; }
    for doll in this.dolls { doll.cure("confuse"); }
    this.dolls = ();
    me.drop(6);
}
fn buff_end(me) { this.free(me); }
