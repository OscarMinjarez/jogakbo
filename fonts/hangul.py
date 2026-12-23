#!/usr/bin/env python3
"""Extracts the Korean glyphs (16x16) from GNU Unifont into hangul.z.

usage: python3 hangul.py unifont-16.0.04.bdf hangul.z

Layout after inflating: 32 bytes per glyph, first U+AC00..U+D7A3, then U+3131..U+318E.
"""
import sys, zlib
wanted = [*range(0xAC00, 0xD7A4), *range(0x3131, 0x318F)]
glyphs, code, rows = {}, None, None
for line in open(sys.argv[1], encoding='utf-8'):
    word = line.split()
    if word[0] == 'ENCODING': code = int(word[1])
    elif word[0] == 'BITMAP': rows = []
    elif word[0] == 'ENDCHAR':
        if len(rows) == 16 and len(rows[0]) == 4: glyphs[code] = bytes.fromhex(''.join(rows))
        rows = None
    elif rows is not None: rows.append(word[0])
missing = [hex(c) for c in wanted if c not in glyphs]
if len(missing) > 1: sys.exit(f'missing glyphs: {missing[:9]}')
data = b''.join(glyphs.get(c, bytes(32)) for c in wanted)
open(sys.argv[2], 'wb').write(zlib.compress(data, 9))
print(len(wanted), 'glyphs, missing', missing)
