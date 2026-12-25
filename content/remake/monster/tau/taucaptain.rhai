// The Tau Captain (50071). Everything is in his `[int data]`: every so many ms (0) he counts the calves (1) with him, and each
// of them makes him recover (2), strike (4) and walk (5) so many percent faster and harder to hit (3). He never tackles by
// himself, only once enough (10) has been done to him from afar (9), of which so much is forgotten each second (11). Then he
// gets ready for so long (14) and runs, from a speed (13) that grows (12); at a wall the ground shakes (6, 7) and he is
// stunned (8). A machine that makes calves (15) is mended by so many percent (17) once it has less than so many left (16).
// How far he runs at most is a guess.
fn buff_tick(me) {
    this.begins(me);
    this.far = max(0.0, (this.far ?? 0.0) - me.number(11) / 60.0);
    if me.every(me.number(0)) { this.lead(me); }
    let n = me.attack_number;
    if n < 0 {
        if this.far >= me.number(10) && me.attack(1) { this.far = 0.0; me.speak(1); }
        return;
    }
    if n != 1 { return; }
    let wall = this.part == 1 && me.blocked;
    let ms = 1100;
    let how = #{ wait: me.number(14), run: 1, from: me.number(13), to: me.number(13) + me.number(12) * ms / 1000, ms: ms };
    if !this.charge(me, how) { return; }
    me.done();
    if !wall { return; }
    me.shake(me.number(6), me.number(7));
    me.suffer(me, "stun", me.number(8));
}

fn lead(me) {
    let calves = me.present(me.number(1));
    if calves > 0 {
        let more = |i| `${me.number(i) * calves}%`;
        me.boost("herd", me.number(0) + 200, #{
            hp_regen_speed: more.call(2), evasion: more.call(3), attack_speed: more.call(4), move_speed: more.call(5)
        });
    }
    for machine in me.things(me.number(15)) {
        if machine.hp < machine.hp_max * me.number(16) / 100 { machine.heal(machine.hp_max * me.number(17) / 100); }
    }
}

fn buff_hurt(me, foe, amount) {
    if abs(foe.x - me.x) >= me.number(9) { this.far = (this.far ?? 0.0) + amount; }
}
