// Suppression Amulet (24010): enemies in its field move slower, jump lower and miss more, champions and bosses less so.
// Its maker gives life, radius, move_slow, jump_slow, hit_down, champ, named, boss.
const LAYERS = [[0, 1], [1, 2], [2, -1]];

fn stand(me, layers) {
    for i in 0..layers.len { me.wear(layers[i][0], layers[i][1]); }
    me.last(this.life);
    this.closing = false;
}

// Its picture waits open in frame 7 and closes in the last 700 ms.
fn frame(me, n) { if n == 7 && !this.closing { me.pause(); } }

fn close(me, layers) {
    if this.closing || me.age < this.life - 700 { return; }
    this.closing = true;
    me.resume();
    for layer in layers { me.drop(layer[0]); }
    me.set_frame(8);
}

fn over(me) { me.done(); }
fn start(me) {
    me.toughen(this.hp);
    this.stand(me, global::LAYERS);
}

fn tick(me) {
    this.close(me, global::LAYERS);
    if !me.every(250) { return; }
    for foe in me.foes_round(this.radius) {
        let share = [1.0, this.champ, this.named, this.boss][max(0, min(foe.rank, 3))];
        foe.boost("oppressiontalisman", 400, #{
            move_speed: -this.move_slow * share, jump_power: -this.jump_slow * share, hit_rate: -this.hit_down * share,
        });
    }
}
