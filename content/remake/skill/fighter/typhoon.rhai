// Giant Twister: grab an enemy and spin it into a twister that draws others in, then rise with it and smash it down.
// Columns: 0 and 1 the twister on the caught and the others, 2 and 3 the final blow on them, 4 its width, 5 and 6 how
// fast she is moved, 7 how long she spins, 8 how far it draws, 9 and 10 how fast. Fixed: 0 time to grab, 1 out of reach
// after, 2 time between hits, 3 how high it draws, 4 how much further when the caught cannot be lifted, in percent.
// How high she is in each frame of the end.
fn heights() { [0, 0, 150, 150, 156, 180, 185, 175, 0] }

fn start(me) {
    switch me.stage {
        0 => {
            this.reach_out(me, 23, me.fixed(0));
            me.effect("typhoon/trygrab", 1);
            me.sound("FT_GO_TYPHOON");
        }
        1 => {
            let foe = this.target;
            me.play("etc", 24);
            me.face(foe);
            me.steer(me.info(5), me.info(6));
            me.last(me.info(7));
            let lifted = this.foe != ();
            if lifted { me.release(foe); }
            let reach = me.info(8) / 2 * if lifted { 1 } else { me.fixed(4) / 100.0 };
            me.make(21017, 0, 0, 0, #{
                foe: foe, lifted: lifted, every: me.fixed(2),
                direct: this.grab_power(me, me.info(0), false, false), indirect: this.grab_power(me, me.info(1), true, false),
                reach: reach, high: me.fixed(3), pull: [me.info(9), me.info(10)],
            });
            // The wind around her: in front, behind and on the ground.
            for layer in [["spin1-1", -1], ["spin1-2", 1], ["spin2-1", -2], ["spin2-2", 2], ["spin3", -100], ["spin4", -101]] {
                me.wear("typhoon/" + layer[0], layer[1]);
            }
            me.sound("GIGANTIC_TYPHOON_LOOP");
        }
        _ => {
            me.stop();
            this.calm(me);
            me.play("etc", 25);
            me.effect("typhoon/finish1", 1);
            this.burst = false;
        }
    }
}

fn hit(me, foe) {
    if me.stage != 0 || this.target != () { return; }
    if this.seize(me, foe) { this.target = foe; me.enter(1); }
    else if foe.alive { this.target = foe; me.invincible(60000); me.enter(1); }
}

fn tick(me) {
    this.slide_on(me);
    if me.stage != 2 { return; }
    let n = min(me.frame, 8);
    let z = if n == 2 { lerp(110, 150, me.age - me.ms_until(2), 100) } else { heights()[n] };
    me.set_height(z);
}

fn frame(me, n) {
    if me.stage != 2 { return; }
    if n == 2 { me.scene("typhoon/finish2", 0, 0, 150); }
    if n == 7 && !this.burst {
        this.burst = true;
        for twister in me.made(21017) {
            twister.remember("burst", 1);
            twister.remember("power", this.grab_power(me, me.info(2), false, false));
            twister.remember("splash", this.grab_power(me, me.info(3), true, false));
            twister.remember("width", me.info(4));
        }
        me.shake(10, 400);
        me.flash([100, 200, 100, 70, 255, 255, 255]);
    }
}

fn over(me) { if me.stage == 1 { me.enter(2); } else { me.done(); } }

fn calm(me) { for name in ["spin1-1", "spin1-2", "spin2-1", "spin2-2", "spin3", "spin4"] { me.drop("typhoon/" + name); } }

fn leave(me) {
    this.calm(me);
    for twister in me.made(21017) { twister.remember("burst", 1); }
    me.invincible(if this.target == () { 0 } else { me.fixed(1) });
    this.let_be(me, me.fixed(1));
}
