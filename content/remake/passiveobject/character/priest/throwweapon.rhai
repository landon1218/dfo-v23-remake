// The giant weapon of Crucifix Wind: it flies forward at 350 px/s (Particle/ThrowWeapon.ptl) for `flies` ms, then
// stops and spins in place, striking every `every` ms with its other attack until its `life` is over.
// Code: 0066f000 (each tick) and 0066ee20 (the change of attack).
fn start(me) {
    me.move_at(350, 0, 0);
    me.equip(this);
    me.sound("WIND_MOVE_LOOP");
    this.staying = false;
}

fn hit(me, foe) { foe.scene("passiveobject/character/priest/animation/throwweaponparticle", 0, 1, foe.height / 2); }

fn tick(me) {
    if !this.staying && me.age >= this.flies {
        this.staying = true;
        me.stop();
        me.strike(0);
        me.equip(this);
    }
    if me.every(this.every) { me.again(); }
}
