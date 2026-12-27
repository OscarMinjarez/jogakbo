#!/bin/sh
# Makes icons.ttf, the icons of the smooth themes, from Phosphor-Fill.ttf of
# https://www.npmjs.com/package/@phosphor-icons/web 2.1.2 ("sh icons.sh Phosphor-Fill.ttf").
# Needs fonttools. Their names are in src/graphics/icon.rs.
python3 -m fontTools.subset "$1" --layout-features='' --no-hinting --desubroutinize \
  --drop-tables+=GSUB,GPOS,GDEF --name-IDs='0,1,2,13,14' --output-file=icons.ttf \
  --unicodes='U+E3FE,U+E46A,U+E2A8,U+E2C2,U+E3DA,U+E2DC,U+E2FA,U+EAE8,U+E24A,U+E6C8,U+E28C,U+E10E,U+E26E,U+E340,U+E3D0,U+E1BC,U+E270,U+E44A,U+E326,U+E210,U+E0CE,U+E328,U+E218,U+E5D0,U+E61A,U+E472,U+E330,U+E2DE'
