// Source: client 00708440.
[combo frames] 1 3 6
[attack step] 100 -300 200 -300
// A running attack comes to a halt over this many frames.
[dash attack brake] 6

// The clothes shown where no avatar is worn (the *_default.equ files).
[outfit] 55400 55820 56600 57000 57800 58200

// What one hears from the fighter. Source: the fields of each class set in its setup code.
[voice]
`dash attack`	`PR_DATK`
`hurt`	`R_PR_DMG`
`die`	`PR_DIE`
`jump`	`PR_JUMP`
`back step`	`PR_BSTEP`
`no mana`	`PR_NOMANA`
`cooling down`	`PR_COOLTIME`
`throw`	`PR_THROW`
[/voice]

// What shows that one has become this sub-class: worn on top of everything else, or specks that rise from this place
// (ahead, before, up) all the time.
[sub-class look]
2	`equipment/character/priest/growtype/infighter.equ`	0 0 0
1	`character/priest/effect/particle/crusader.ptl`	0 1 0
2	`character/priest/effect/particle/infighter.ptl`	12 1 55
3	`character/priest/effect/animation/exorcist/*`	-38 -1 105
[/sub-class look]
