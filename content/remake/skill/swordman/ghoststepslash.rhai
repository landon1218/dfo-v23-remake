// Phantasmal Slayer: pass through everyone ahead like a ghost; the cuts open a moment later.
// It can only be used while Ghost Step hides him.
fn ready(me) { me.boosted("ghost gone") }

fn start(me) {
    me.stop();
    switch me.stage {
        0 => {
            me.play("etc", 18);
            for n in 1..=2 { me.effect("ghoststep/slashready" + n, n - 3); }
            me.invincible(1500);
            me.sound("KEIGA_ATK");
        }
        1 => {
            me.play("etc", 19);
            for n in 1..=2 { me.effect("ghoststep/slashmove" + n, n - 3); }
            me.scene("ghoststepslash/dust", 0, 0, 0);
            me.scene("passiveobject/character/swordman/animation/ghoststepslash1", 0, 1, 0);
            me.scene("passiveobject/character/swordman/animation/ghoststepslash2", 0, 2, 0);
            let from = me.x;
            me.shift(me.fixed(0), 0);
            me.effect("ghoststepslash/move", 1);
            this.foes = [];
            for foe in me.foes((me.x - from).abs() + 40, 30, 45) {
                me.hold(foe, (foe.x - me.x) * me.ahead, foe.y - me.y, foe.z);
                this.foes.push(foe);
            }
        }
        _ => {
            me.play("etc", 19);
            me.set_frame(2);
            me.pause();
            for foe in this.foes {
                foe.scene("character/swordman/effect/animation/ghoststepslash/skull", 0, 1, foe.height);
            }
        }
    }
}

fn tick(me) {
    if me.stage != 2 { return; }
    let cut = 240;
    if me.after(cut) && !this.foes.is_empty() {
        this.blow(me, 21, me.info(0));
        for foe in this.foes {
            if !foe.alive { continue; }
            foe.scene("character/swordman/effect/animation/ghoststepslash/slash2", 0, 1, foe.height / 2);
            foe.scene("character/swordman/effect/animation/ghoststepslash/slash1", 0, 2, foe.height / 2);
            me.hit(foe);
        }
        me.shake(4, 200);
    }
    if me.after(cut + me.tuned("gss release delay")) {
        for foe in this.foes { me.throw_off(foe, 100, 200); }
    }
    if me.age >= cut + me.tuned("gss release delay") + me.tuned("gss after delay") || this.foes.is_empty() { me.done(); }
}

fn over(me) { if me.stage < 2 { me.enter(me.stage + 1); } }
