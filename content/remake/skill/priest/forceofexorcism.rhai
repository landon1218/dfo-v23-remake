// Force of Exorcism: his ordinary blows harm the undead, demons and spirits more. Fixed: 0 by how many percent.
fn buff_tick(me) {
    if me.attack_number >= 0 || me.doing("dash attack") || me.doing("jump attack") { me.unholy(100 + me.fixed(0)); }
}
