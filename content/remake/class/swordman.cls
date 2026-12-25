// What the original keeps in code rather than data. Source: client 00720d40.
// A basic attack may chain into the next one from this frame on, one number per link.
[combo frames] 5 4
// Step in: speed and slowdown standing still, then the same with forward held.
[attack step] 100 -300 200 -300
// A running attack comes to a halt over this many frames.
[dash attack brake] 4

// The clothes shown where no avatar is worn (the *_default.equ files).
[outfit] 39400 40600 41000 41800 42200

// What one hears from the fighter. Source: the fields of each class set in its setup code.
[voice]
`attack`	`R_SM_ATK`
`jump attack`	`R_SM_JUMP_ATK`
`dash attack`	`SM_THRUST`
`hurt`	`R_SM_DMG`
`die`	`SM_DIE`
`jump`	`SM_JUMP`
`back step`	`SM_BACKSTEP`
`no mana`	`SM_COOLTIME`
`cooling down`	`SM_COOLTIME`
`throw`	`SM_THROW`
[/voice]

// What shows that one has become this sub-class: worn on top of everything else, or specks that rise from this place
// (ahead, before, up) all the time.
[sub-class look]
1	`equipment/character/swordman/growtype/weaponmaster.equ`	0 0 0
3	`equipment/character/swordman/growtype/berserker.equ`	0 0 0
4	`equipment/character/swordman/growtype/asura.equ`	0 0 0
2	`character/swordman/effect/particle/soulbringer.ptl`	0 1 0
[/sub-class look]
