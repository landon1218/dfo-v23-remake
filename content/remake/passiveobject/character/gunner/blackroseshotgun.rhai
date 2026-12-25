// The one of the Black Rose with the shotgun (22230).
fn start(me) {
    this.rose_start(me, #{
        file: "blackroseshotgun", thing: 22234, at: 400, sound: "BL_SHOTCUN", voice: "AN",
        flashes: ["blackroseshotguneffect1", "blackroseshotguneffect2"],
    });
}

fn tick(me) { this.rose_tick(me); }
fn over(me) { this.rose_over(me); }
