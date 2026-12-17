// Quick Rebound: up to a crouch at once, untouchable for as long as the key is held.
const USE = ["hurt", "jump when down"];

fn start(me) {
    me.play("sit");
    me.pause();
    me.last(max(me.info(0), me.fixed(0)));
    me.invincible(me.fixed(0));
}

fn tick(me) {
    if me.age < me.fixed(0) { return; }
    if me.holds("jump") || me.holds("skill") { me.invincible(50); } else { me.done(); }
}
