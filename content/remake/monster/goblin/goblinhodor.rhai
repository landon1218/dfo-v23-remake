// Panzer Hodor (900). Attack 0 is his club, 1 makes him faster, 2 is a smash that stuns, 3 a stone, 4 three stones one after
// the other, 5 five at once and 6 a bomb. `[int data]`: 0-2 how much faster at walking and striking and for how long, 3-4 his size
// in percent by level, 5-11 from which level of the skill on he knows each.
const NAME = "summonhodor";

fn buff_start(me) { me.size(me.by_level(3, 4)); }

fn buff_tick(me) {
    if this.called_by(me, global::NAME, [5, 6, 7, 8, 9, 10, 11], 4) && me.attack_number == 2 {
        me.status("stun", [this.taught_by(me, global::NAME, 11, 1000) / 10, this.taught_by(me, global::NAME, 12, me.char_level)]);
    }
    switch me.attack_number {
        1 => if this.at(me, 2) { me.boost("hurry", me.number(2), #{ move_speed: me.number(0), attack_speed: me.number(1) }); },
        3 => if this.at(me, 2) { this.stone(me, 0); },
        4 => for frame in [2, 6, 10] { if this.at(me, frame) { this.stone(me, 0); } },
        5 => if this.at(me, 2) { for n in -2..3 { this.stone(me, n * 18); } },
        6 => if this.at(me, 2) { me.fling("monster/goblin/particle/bomb.ptl", 30370, 20, 1, 40); },
    }
}

fn stone(me, aside) { me.fling("monster/goblin/particle/throwstone.ptl", 30372, 20, aside, 50); }
