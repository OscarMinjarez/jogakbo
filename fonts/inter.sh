#!/bin/sh
# Makes inter.ttf, the letters of the smooth themes, from the variable font of
# https://github.com/google/fonts/tree/main/ofl/inter ("sh inter.sh Inter.ttf"). Needs fonttools.
python3 -m fontTools.varLib.instancer "$1" wght=600 opsz=20 -o static.ttf
python3 -m fontTools.subset static.ttf --layout-features='' --no-hinting --desubroutinize \
  --drop-tables+=GPOS,GSUB,GDEF,STAT,MVAR,HVAR --name-IDs='0,1,2,13,14' --output-file=inter.ttf \
  --unicodes='U+20-7E,U+A0-17F,U+2010-2015,U+2018-201E,U+2020-2022,U+2026,U+20AC,U+2122,U+2190-2193,U+2212'
rm static.ttf
