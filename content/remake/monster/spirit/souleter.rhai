// The Soul Eater (50069). Attack 1 is a flight at its target (`[etc motion]` 3), 2 takes away what strengthens its foes and
// is only used if there is something, 3 devours the ghosts that a Soul Bender called. `[int data]`: so likely (1) mana explodes (30381) within so many px (2, 3) of it, so many ms after a warning (4).
// That this is where its flight ends, how fast that is and that it explodes in three places is a guess.
fn buff_tick(me) {
    this.begins(me);
    let n = me.attack_number;
    if n < 0 {
        let foe = me.target;
        if !this.feels_like(me, 2000, 50) { return; }
        if !this.ghosts(me).is_empty() && me.attack(3) { me.speak(2); return; }
        for f in me.foes_round(400) { if f.blessed { me.attack(2); return; } }
        if abs(foe.x - me.x) > 110 && abs(foe.x - me.x) < 320 { me.attack(1); }
    } else if n == 1 {
        if this.part == 0 && this.at(me, 1) {
            this.part = 1;
            this.time = 0.0;
            let way = this.toward(me, 350.0);
            me.play("etc", 3);
            me.strike_as("attack", 1);
            me.move_at(way[0] / 0.6, way[1] / 0.6, 0);
        } else if this.part == 1 && (this.time > 600 || me.blocked) {
            this.part = 2;
            me.stop();
            if me.chance(me.number(1)) {
                me.speak(1);
                for i in 0..3 {
                    me.make(30381, me.random(-me.number(2), me.number(2)), me.random(-me.number(3), me.number(3)), 40,
                        #{ after: me.number(4) + i * 120 });
                }
            }
            me.done();
        }
    } else if n == 2 && this.at(me, 8) {
        me.speak(0);
        for foe in me.foes_round(400) { foe.unbless(100); }
        me.flash([50, 100, 300, 50, 60, 0, 90]);
    } else if n == 3 && this.at(me, min(8, me.frames - 1)) {
        for ghost in this.ghosts(me) { ghost.fade(1); }
        me.flash([50, 100, 300, 50, 60, 0, 90]);
    }
}

// Kazan, Saya, Bremen, Rhasa and Blache's swamp, as far as its other powers reach.
fn ghosts(me) {
    let all = [];
    for index in [20011, 20012, 20013, 20042, 20053] { all += me.things(index); }
    all.filter(|g| abs(g.x - me.x) < 400 && abs(g.y - me.y) < 200)
}
