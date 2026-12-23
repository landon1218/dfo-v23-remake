// Miasma's steam (30514). From its `[int data]`: 1000 HP, it goes after people, scalds those within 50 every two
// seconds and makes their attacks 20 percent slower.
fn start(me) {
    me.gravity(0);
    me.toughen(1000);
    me.disarm();
}

fn tick(me) {
    let foes = me.foes(1000, 1000, 500).filter(|f| f.is_player);
    if foes.len > 0 {
        let f = foes[0];
        let far = sqrt((f.x - me.x) * (f.x - me.x) + (f.y - me.y) * (f.y - me.y));
        if far > 8 { me.move_at((f.x - me.x) * me.ahead / far * 70, (f.y - me.y) / far * 70, 0); } else { me.stop(); }
    }
    if me.every(200) {
        me.burst("passiveobject/monster/cosmofiend/particle/steam" + (2 + me.pick(2)) + ".ptl", 0, 0, 0);
    }
    if me.every(2000) {
        me.strike("passiveobject/monster/cosmofiend/attackinfo/steam.atk");
        for foe in me.foes_round(50) {
            if !foe.is_player { continue; }
            me.hit(foe);
            foe.boost("steam", 2500, #{ attack_speed: "-20%" });
        }
        me.disarm();
    }
}
