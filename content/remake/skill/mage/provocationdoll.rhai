// Cheeky Doll Shururu: throws Shururu (23017) which taunts nearby enemies and reduces their magical defense.
// With Jackyl (improvedshururu) learned, Shururu walks forward and explodes (23038/23039) on end or re-press!
// Columns: 0 duration ms, 1 taunt diameter, 2 mag def-, 3 monster level. Fixed: 0 rest after.
const USE = ["again"];

fn start(me) {
    let existing = me.made(23017);
    if existing.len > 0 && me.level_of("improvedshururu") > 0 {
        for doll in existing { doll.remember("detonate", 1); }
        return me.done();
    }
    if !this.cast(me, 0, 0, 0, 0, me.fixed(0)) {
        return;
    }
    let life = me.info(0);
    let jackyl = me.level_of("improvedshururu") > 0;
    if jackyl && me.level_of("friendlyjol") > 0 {
        life += me.info_of("friendlyjol", 4);
    }
    me.make(23017, 70, 0, 0, #{
        life: life,
        radius: me.info(1) / 2,
        mdef_down: me.info(2),
        jackyl: jackyl,
        blast_ok: if jackyl { me.info_of("improvedshururu", 0) } else { 0 },
        blast_great: if jackyl { me.info_of("improvedshururu", 1) } else { 0 },
        blast_size: if jackyl { me.info_of("improvedshururu", 2) } else { 100 },
    });
}

fn over(me) { this.after_cast(me); }
