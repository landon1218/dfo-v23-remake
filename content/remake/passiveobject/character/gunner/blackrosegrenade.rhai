// The one of the Black Rose with the grenades (22233).
fn start(me) {
    this.rose_start(me, #{
        file: "blackrosegrenade", thing: 22236, at: 400, sound: "BL_SHELL", voice: "RO",
        flashes: ["blackrosegrenadeeffect1", "blackrosegrenadeeffect2", "blackrosegrenadeeffect3"],
    });
}

fn tick(me) { this.rose_tick(me); }
fn over(me) { this.rose_over(me); }
