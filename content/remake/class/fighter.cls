// Source: client 00695ef0.
[combo frames] 1 1 4
[attack step] 600 -10000 1200 -10000
// A running attack comes to a halt over this many frames.
[dash attack brake] 2

// The clothes shown where no avatar is worn (the *_default.equ files).
[outfit] 43400 44600 45000 45800 46200

// What one hears from the fighter. Source: the fields of each class set in its setup code.
[voice]
`jump attack`	`R_FT_KICK_JUMP`
`dash attack`	`R_FT_PAM_BREAST`
`hurt`	`R_FT_DMG`
`die`	`R_FT_DIE`
`jump`	`FT_JUMP`
`back step`	`FT_BACKSTEP`
`no mana`	`FT_COOLTIME`
`cooling down`	`FT_COOLTIME`
`throw`	`FT_THROW`
[/voice]

// What shows that one has become this sub-class: worn on top of everything else, or specks that rise from this place
// (ahead, before, up) all the time.
[sub-class look]
2	`equipment/character/fighter/growtype/striker.equ`	0 0 0
3	`equipment/character/fighter/growtype/streetfighter.equ`	0 0 0
4	`equipment/character/fighter/growtype/grabbler.equ`	0 0 0
1	`character/fighter/effect/particle/nenmaster.ptl`	0 1 0
[/sub-class look]
