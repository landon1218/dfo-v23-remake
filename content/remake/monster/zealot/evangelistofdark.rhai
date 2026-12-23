// The Minister of Shadows (50012) throws daggers: plain ones (30014) and his own of darkness (30042). Attack 3 is for when
// somebody is near (`[attack kind]`: 200 px, never by itself): he prays (`[etc motion]` 2, 4 to 6) for 3.5 s behind a
// barrier (3). What he prays for is unknown; that the barrier holds off nine tenths, and how often he does it, is a guess.
fn buff_tick(me) {
    this.throw_dagger(me, 30014, 30042);
    this.cool = (this.cool ?? 0.0) - 1000.0 / 60;
    if me.act_number == 2 { return; }
    if this.praying == true { this.circle(me, false); me.drop(3); me.unward(); }
    if this.cool > 0 || me.hp > me.hp_max * 0.6 || me.foes(200, 200, 70).is_empty() || !me.act(2) { return; }
    this.cool = 15000.0;
    this.circle(me, true);
    me.wear(3, 1);
    me.ward(90, 90);
}
