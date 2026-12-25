// Sandor the Black Knight (901). Attack 0 is a swing and 1 a thrust, 2 heals him, 3 protects the party, 4 makes him withstand
// status effects, 5 taunts, 6 is an aura that raises defense. `[int data]`: 0-1 how often he raises his guard in percent, at levels 1 to 5
// and above, 2-3 attack 4: percent and ms, 4-5 attack 5: how far and ms, 6-8 attack 6: percent, how far and ms, 9-10 his size, 11 percent
// of his health that comes back, 12-16 from which level of the skill on he knows attacks 0, 1, 4, 5 and 6, 17-18 attack 3: how far, ms.
// Under his protection others lose the skill's column 11 in percent less; that he loses it instead is not done.
const NAME = "summonsandor";

fn buff_start(me) {
    me.size(me.by_level(9, 10));
    me.sound("SANDOR_INVOKE");
}

fn buff_tick(me) {
    this.called_by(me, global::NAME, [12, 13, -1, -1, 14, 15, 16], 4);
    if me.attack_number < 2 || !this.at(me, 2) { return; }
    switch me.attack_number {
        2 => me.heal(me.hp_max * me.number(11) / 100),
        3 => {
            let less = this.taught_by(me, global::NAME, 11, 5);
            for one in me.friends_round(me.number(17)) {
                if one != me { one.boost("sandor's protection", me.number(18), #{ physical_cut: less, magical_cut: less }); }
            }
        }
        4 => me.boost("firm", me.number(3), #{ all_active_status_resistance: me.number(2) }),
        5 => for foe in me.foes_round(me.number(4)) { me.provoke(foe, me.number(5)); },
        6 => for one in me.friends_round(me.number(7)) {
            let more = me.number(6) + "%";
            one.boost("sandor's aura", me.number(8), #{ equipment_physical_defense: more, equipment_magical_defense: more });
        },
    }
}

// Now and then he raises his guard and next to nothing gets through for a while: a guess.
fn buff_hurt(me, foe, amount) {
    let level = this.taught_level(me);
    if me.chance(me.number(if level > 5 { 1 } else { 0 })) && me.act(0) {
        me.boost("guard", 3000, #{ physical_cut: 90, magical_cut: 90 });
        me.sound("SHIELD_FLASH");
    }
}

fn taught_level(me) { let m = me.master; if m == () { 1 } else { m.level_of(global::NAME) } }
