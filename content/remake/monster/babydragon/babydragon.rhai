// Freet the young dragon (60030). Attack 0 is a bite, 1 a needle (30566), 2 a ball of fire (30565), 3 a breath of fire.
// `[int data]`: from which level of the skill on it knows each. The skill's columns 7 to 10 are the strength of each.
const NAME = "summonbabydragon";

fn buff_tick(me) {
    if me.age > 500 && this.first != true { this.first = true; me.rest(0, 0); }
    // It bites as often as it can: only the others rest.
    if this.called_by(me, global::NAME, [0, 1, 2, 3], 3) {
        let n = me.attack_number;
        me.rest(0, 1500);
        if n == 0 || n == 3 { me.power(this.taught_by(me, global::NAME, 7 + n, 200)); }
        if n == 2 { me.effect(0, 1); me.effect(1, 1); }
    }
    let n = me.attack_number;
    if n == 3 && me.frame > 7 && me.every(60) { me.burst("monster/babydragon/particle/flamethrower.ptl", 40, 0, 45); }
    if n < 1 || n > 2 || !this.at(me, if n == 1 { 9 } else { 7 }) { return; }
    let power = this.taught_by(me, global::NAME, 7 + n, 300);
    if n == 1 { me.fling("monster/babydragon/particle/niddle.ptl", 30566, 40, 1, 45, #{ power: power }); return; }
    me.effect(2, 1);
    me.fling("monster/babydragon/particle/fireball.ptl", 30565, 50, 1, 45, #{ power: power });
}
