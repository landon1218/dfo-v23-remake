// Echeverria, king of the spirits (904). Attack 0 is his hand, 1 a wave (30553), 2 three bolts of lightning (30562), 3 an aura for the
// spirits, 4 takes them into himself when he is nearly beaten, 5 a beam (30555). Each spirit about makes him stronger, and he
// may be somewhere else in no time.
// `[int data]`: 0-3 percent more attack, defense, walking and striking speed for each spirit, 4-8 the same of the aura, and its ms, 9-14
// of attack 4, the health it brings and its ms, 15 how often he can, 17-18 his size, 19-20 how often the aura and the healing work,
// 21-22 how many shadows he leaves and ms between, 23-24 each so many ms he vanishes with this chance, 25-26 first bolt ahead and px between, 28-30 from
// which level of the skill on he knows attacks 0, 1, 3, then 2, then 5.
const NAME = "summonecheverra";
const SPIRITS = [60006, 60007, 60008, 60009, 60020, 60021, 60022, 60023];

fn buff_start(me) {
    me.size(me.by_level(17, 18));
    me.sound("ECHEVERRA_INVOKE");
    this.fed = 0;
    this.rested = 0;
}

fn spirits(me) {
    let m = me.master;
    let all = [];
    if m != () { for kind in global::SPIRITS { all += m.made(kind); } }
    all
}

fn stronger(me, one, key, ms, first, times) {
    one.boost(key, ms, #{
        equipment_physical_attack: me.number(first) * times + "%",
        equipment_magical_attack: me.number(first) * times + "%",
        equipment_physical_defense: me.number(first + 1) * times + "%",
        equipment_magical_defense: me.number(first + 1) * times + "%",
        move_speed: me.number(first + 2) * times + "%",
        attack_speed: me.number(first + 3) * times + "%",
    });
}

fn buff_tick(me) {
    if me.every(500) {
        let about = this.spirits(me).len;
        if about > 0 { this.stronger(me, me, "spirits about", 700, 0, about); }
        // Its fourth is only for when he is nearly beaten.
        if me.hp > me.hp_max * 0.15 || about == 0 || this.fed >= me.number(15) { me.rest(4, 700); }
        if about == 0 { me.rest(3, 700); }
    }
    this.called_by(me, global::NAME, [28, 28, 29, 28, 28, 30], 4);
    if me.attack_number < 0 {
        if me.every(me.number(23)) && me.chance(me.number(24)) { this.vanish(me); }
        return;
    }
    switch me.attack_number {
        0 => if this.at(me, 1) { me.sound("ECHEVERRA_ARM_ATK"); me.effect(3, 1); me.effect(4, 1); },
        1 => if this.at(me, 1) {
            me.sound("ECHEVERRA_WAVE");
            me.effect(5, 1);
            me.effect(6, 1);
            me.fling("monster/spikeking/particle/grandwave.ptl", 30553, 60, 1, 45, #{ percent: this.taught_by(me, global::NAME, 10, 100) });
        },
        2 => for i in 0..3 {
            if this.time >= 600 + i * 200 && !this.did.contains(100 + i) {
                this.did.push(100 + i);
                me.make(30562, me.number(25) + i * me.number(26), 1, 0, #{ percent: this.taught_by(me, global::NAME, 11, 100) });
            }
        },
        3 => if this.at(me, 3) { me.sound("ECHEVERRA_INTENSE_AURA"); for one in this.spirits(me) { this.stronger(me, one, "the king's aura", me.number(8), 4, 1); one.effect("monster/spikeking/animation_spikeking/aura", -1); } },
        4 => if this.at(me, 3) {
            this.fed += 1;
            me.effect(1, 1);
            for one in this.spirits(me) {
                one.effect(2, 1);
                one.fade(300);
                me.heal(me.hp_max * me.number(13) / 100);
            }
            this.stronger(me, me, "spirits within", me.number(14), 9, 1);
        },
        5 => {
            if this.at(me, 0) { me.effect(7, 1, 45, -45); }
            if this.at(me, 3) { me.make(30555, 60, 1, 45, #{ percent: this.taught_by(me, global::NAME, 12, 100) }); }
        }
    }
}

// Beside its target from one moment to the next.
fn vanish(me) {
    let foe = me.target;
    if foe == () || abs(foe.x - me.x) < 150 { return; }
    let way = if foe.x > me.x { 1 } else { -1 };
    let from = me.x;
    me.shift_to(foe.x - way * 90, foe.y);
    let far = (me.x - from) / me.number(21);
    for i in 0..me.number(21) {
        let back = (me.number(21) - i) * far;
        me.scene("monster/spikeking/animation_spikeking/move", -back * me.ahead, 0, 0);
    }
}
