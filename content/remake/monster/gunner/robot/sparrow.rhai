// Sparrow (60025), which its factory (22255) sends out. It has no motion of its own but one for each of the five ways its
// guns can point (`[etc motion]` 1 to 5 its body, 6 to 10 how it fires). How it flies about is a guess.
fn buff_start(me) {
    me.hover(true);
    me.gravity(0);
    me.set_height(60);
    me.act(0);
    me.sound("SPARROW_CREATE");
    this.next = 800.0;
    this.left = 0;
    this.look = 1;
    this.place = [me.random(-80, 80), me.random(-40, 40), me.random(95, 130)];
}

fn buff_tick(me) {
    let m = me.master;
    if !me.alive || me.recall("boom") > 0 {
        if this.burst == true { return; }
        this.burst = true;
        let given = #{};
        if m != () { given = #{ by: m, percent: m.info_of("sparrowfactory", 4), size: m.fixed_of("sparrowfactory", 7) }; }
        me.make(22257, 0, 0, 0, given);
        return me.fade(0);
    }
    if m == () { return; }
    let foe = this.prey;
    if foe == () || !foe.alive || abs(foe.x - me.x) > m.fixed_of("sparrowfactory", 4) / 2 {
        let near = me.foes_round(m.fixed_of("sparrowfactory", 3) / 2);
        foe = if near.is_empty() { () } else { near[0] };
        this.prey = foe;
    }
    // Above the one it is after, on the side it came from, or else about whoever built it.
    let to = if foe == () { [m.x + this.place[0], m.y + this.place[1], this.place[2]] }
        else { [foe.x + (if foe.x > me.x { -90 } else { 90 }) + this.place[0] / 3, foe.y + this.place[1] / 4, this.place[2]] };
    let how = |far, most| max(-most, min(most, far * 3.0));
    me.move_at(how.call((to[0] - me.x) * me.ahead, 250.0), how.call(to[1] - me.y, 150.0), how.call(to[2] - me.z, 150.0));
    if foe != () { me.face(foe); } else if abs(to[0] - me.x) > 20 { me.face(to[0] < me.x); }
    let n = 1;
    if foe != () {
        let deep = max(0.0, me.z - foe.z - foe.height / 2);
        n = 1 + min(4, max(0, ((deep / max(1.0, abs(foe.x - me.x))).atan() * 8 / PI()).round().to_int()));
    }
    if me.act_number < 0 { me.act(n); this.look = n; }
    else if n != this.look && me.age > 480 { this.look = n; me.play("etc", n); }
    this.next -= 1000.0 / 60;
    if foe == () || this.next > 0 || me.age < 700 { return; }
    if this.left <= 0 { this.left = m.fixed_of("sparrowfactory", 6); }
    this.left -= 1;
    this.next = if this.left > 0 { 120.0 } else { m.fixed_of("sparrowfactory", 5) * 1.0 };
    me.effect(5 + n, 1);
    me.sound("R_SPARROW_ATK");
    let way = [(foe.x - me.x) * me.ahead, foe.y - me.y, foe.z + foe.height / 2 - me.z];
    let far = max(1.0, (way[0] * way[0] + way[1] * way[1] + way[2] * way[2]).sqrt());
    for side in [-5, 5] {
        me.make(22256, 10, side, side, #{
            by: m,
            percent: m.info_of("sparrowfactory", 3),
            way: [way[0] / far * 800, way[1] / far * 800, way[2] / far * 800],
            time: min(500, far / 0.8),
        });
    }
}
