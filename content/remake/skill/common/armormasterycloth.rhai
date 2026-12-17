// Cloth Armor Mastery. Each piece counts for its share; `armor_grade` grows with a tenth of the grades.
fn passive(me) {
    let part = me.armor_share("cloth");
    me.gift(#{
        mp_regen_speed: this.share(me.fixed(0) * part),
        cast_speed: me.fixed(1) * part,
        mp_max: this.share(me.fixed(2) * part),
        intelligence: me.fixed(3) * part + me.fixed(4) * me.armor_grade("cloth"),
    });
}
