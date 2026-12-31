//! The drawings of the hats and of the hair.

/// Its rows, and in which row of the head the last one is.
pub type Drawing = (&'static str, i32);

pub const TEJANA: Drawing = (
    "\
.....WWW..WWW.....
....WWWWWWWWWW....
....WWWWWWWWWW....
....KKKYYKKKKK....
W..WWWWWWWWWWWW..W
WWWWWWWWWWWWWWWWWW
.SSSSSSSSSSSSSSSS.",
    3,
);

pub const COWBOY: Drawing = (
    "\
.....TTT..TTT.....
....TTTTTTTTTT....
....TTTTTTTTTT....
....NNNNNNNNNN....
T..TTTTTTTTTTTT..T
TTTTTTTTTTTTTTTTTT
.tttttttttttttttt.",
    3,
);

pub const CHARRO: Drawing = (
    "\
..........KKKKKK..........
.........KKKKKKKK.........
.........KYKKKKYK.........
Y........KKYKKYKK........Y
KY.......YYYYYYYY.......YK
KKYYKKKKKKKKKKKKKKKKKKYYKK
.KKKKYKKYKKYKKYKKYKKYKKKK.
..KKKKKKKKKKKKKKKKKKKKKK..",
    3,
);

pub const STRAW: Drawing = (
    "\
.....TTTTTT.....
....TTTTTTTT....
....RRRRRRRR....
.TTTTTTTTTTTTTT.
TTTTTTTTTTTTTTTT
.tttttttttttttt.",
    3,
);

pub const CAP: Drawing = (
    "\
...RRRRRRRR.....
..RRRRRRRRRR....
..RRRWWWRRRR....
..RRRRRRRRRR....
..KKKKKKKKKKRRRR
............RRRR",
    4,
);

pub const RASTA: Drawing = (
    "\
....RRRRRR....
..RRRRRRRRRR..
.YYYYYYYYYYYY.
.YYYYYYYYYYYY.
.GGGGGGGGGGGG.
.KKKKKKKKKKKK.
NN..........NN
N............N
NN..........NN
N............N
NN..........NN",
    8,
);

pub const FEDORA: Drawing = (
    "\
....DDD.DDD.....
...DDDDDDDDDD...
...DDDDDDDDDD...
...RRRRRRRRRR...
DDDDDDDDDDDDDDDD
.KKKKKKKKKKKKKK.",
    3,
);

pub const BERET: Drawing = (
    "\
......M.......
...MMMMMMMM...
.MMMMMMMMMMMM.
MMMMMMMMMMMMMM
.MMMMMMMMMMMM.",
    3,
);

pub const AFRO: Drawing = (
    "\
.....NNNNNNNN.....
...NNNNNNNNNNNN...
..NNNNNNNNNNNNNN..
.NNNNNNNNNNNNNNNN.
.NNNNNNNNNNNNNNNN.
NNNNNNNNNNNNNNNNNN
NNNNNNNNNNNNNNNNNN
NNNN..........NNNN
NNN............NNN
NNN............NNN
.NN............NN.",
    7,
);

pub const LONG_HAIR: Drawing = (
    "\
....NNNNNNNN....
..NNNNNNNNNNNN..
.NNNNNNNNNNNNNN.
NNNNNNNNNNNNNNNN
NNNN...NN...NNNN
NNN..........NNN
NNN..........NNN
NNN..........NNN
NNN..........NNN
NNN..........NNN
NNN..........NNN
NNN..........NNN
.NN..........NN.",
    11,
);

pub const FRINGE: Drawing = (
    "\
....VVVVVV....
..VVVVVVVVVV..
.VVVVVVVVVVVV.
.VVVVVVVVVVVV.
.VVVVVVVVVVVV.
.VVV.VVVV.VVV.
.VV...VV...VV.",
    5,
);

pub const BOW: Drawing = (
    "\
PPP....PPP
PPPP..PPPP
PPPPMMPPPP
PPPPMMPPPP
PPPP..PPPP
PPP....PPP",
    3,
);

pub const STAR: Drawing = (
    "\
......Y..
.....YYY.
...YYYYYY
....YYYYY
....YY.YY",
    3,
);

pub const WIG: Drawing = (
    "\
.....WWWWWWWW.....
...WWWWWWWWWWWW...
..WWWSWWWWWWSWWW..
.WWWWWWSWWSWWWWWW.
WWWW..........WWWW
WSW............WSW
WWW............WWW
WSW............WSW
WWW............WWW",
    8,
);

pub const SANTA: Drawing = (
    "\
......RRRR......
....RRRRRRRR....
...RRRRRRRRRRR..
..RRRRRRRRRRRRWW
..RRRRRRRRRR..WW
.WWWWWWWWWWWWW..
.WWWWWWWWWWWWW..",
    3,
);

pub const WITCH: Drawing = (
    "\
........KKK.......
.......KKKK.......
.......KKKKK......
......KKKKKK......
.....KKKKKKKK.....
.....OOOYYOOO.....
KKKKKKKKKKKKKKKKKK
.KKKKKKKKKKKKKKKK.",
    3,
);

pub const PARTY: Drawing = (
    "\
....YY....
....YY....
....PP....
...PCCP...
...PPPP...
..YPPPYP..
..PPCPPP..
.PPPPPCPP.",
    2,
);

pub const CROWN: Drawing = (
    "\
Y...Y...Y
YY.YYY.YY
YYYYYYYYY
YRYYBYYRY
YYYYYYYYY",
    2,
);

pub const MARIGOLDS: Drawing = (
    "\
..OO..MM..OO..
.OYYOMYYMOYYO.
OOYYOMYYMOYYOO
.OOOOOMMOOOOO.
..g..g..g..g..",
    4,
);

pub const GAT: Drawing = (
    "\
......KKKKKKKK......
......KKKKKKKK......
......KKKKKKKK......
......DDDDDDDD......
KKKKKKKKKKKKKKKKKKKK
.DDDDDDDDDDDDDDDDDD.",
    3,
);

pub const TEXANA: Drawing = (
    "\
.....DDD..DDD.....
....DDDDDDDDDD....
....DSDDDDDDDD....
....SSSYYSSSSS....
D..DDDDDDDDDDDD..D
DDDDDDDDDDDDDDDDDD
.KKKKKKKKKKKKKKKK.",
    3,
);

pub const MOHAWK: Drawing = (
    "\
....G.G...
..G.GGG.G.
..GGGGGGG.
...GgGgG..
...GGgGG..
...GgGgG..
....GGG...
....ggg...",
    4,
);

pub const PANAMA: Drawing = (
    "\
....WWW.WWW.....
...WWWWWWWWWW...
...WWWWWWWWWW...
...KKKKKKKKKK...
WWWWWWWWWWWWWWWW
.SSSSSSSSSSSSSS.",
    3,
);

pub const BOWLER: Drawing = (
    "\
....BBBBBB....
...BBCBBBBB...
...BBBBBBBB...
...KKKKKKKK...
BBBBBBBBBBBBBB
.KKKKKKKKKKKK.",
    3,
);

pub const BANDANA: Drawing = (
    "\
.RRRRRRRRRRRR...
.RWRRWRRWRRWRRR.
.RRRRRRRRRRRR.RR
..............RR
.............RR.",
    7,
);

pub const SLICK: Drawing = (
    "\
...KKKKKKKK...
..KKSSDKKKKK..
.KKDSKKKKKKKK.
.KKKKKKKKKKKK.
.KKK......KKK.
.K..........K.",
    4,
);

pub const POMPADOUR: Drawing = (
    "\
....KKKKKKK...
..KKKDDDKKKK..
.KKKDDKKKKKKK.
.KKKKKKKKKKKK.
.KKKKKKKKKKKK.
.KK........KK.",
    4,
);

pub const ROSE_COMB: Drawing = (
    "\
......KK......
...KKKKKKKK...
..KKKKKKKKRRR.
.KKKKKKKKKRMRR
.KKKK..KKKRRRR
.KK......KKRR.",
    5,
);

pub const FEATHERS: Drawing = (
    "\
...V....YY....C...
.M.VV..YYYY..CC.G.
.MM.VV.YOOY.CC.GG.
..MMVVVYOOYCCCGG..
...MMVVYOOYCCGG...
....YYYYRRYYYY....
....YRYYYYYYRY....",
    3,
);

pub const TURBAN: Drawing = (
    "\
.....OOOO.....
...OOOORROO...
..OOOORYYROO..
.OOOOOORROOOO.
.ROOOOOOOOOOR.
..RROOOOOORR..",
    4,
);

pub const BEANIE: Drawing = (
    "\
......SS......
...BBBBBBBB...
..BBCBBBBBBB..
.BBBBBBBBBBBB.
.BBBBBBBBBBBB.
.DSDSDSDSDSDS.",
    4,
);

pub const PROPELLER: Drawing = (
    "\
..CCC....MMM..
......YY......
...RRRBBYYY...
..RRRBBBBYYY..
.RRRRBBBBYYYY.
.KKKKKKKKKKKK.",
    3,
);
