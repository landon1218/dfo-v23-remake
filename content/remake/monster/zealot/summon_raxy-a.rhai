// A zealot of the GBL called by others (60102). The original has a motion (`[etc motion]` 0) and words for how he takes his own life. That he
// does so when nearly beaten, and not always, is a guess.
fn buff_tick(me) {
    this.show_fury(me);
    if me.act_number == 0 {
        this.ms = (this.ms ?? 0.0) + 1000.0 / 60;
        if this.ms >= 1300 { me.perish(); }
        return;
    }
    this.ms = 0.0;
    if this.thought == true || me.hp > me.hp_max * 0.1 { return; }
    this.thought = true;
    this.wants = me.chance(25);
    if this.wants && me.act(0) { me.speak(0); }
}
