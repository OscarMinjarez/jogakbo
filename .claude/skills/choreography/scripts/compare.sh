#!/bin/bash
# The video above and the cats below, at the same beats. Run it from the folder of Jogakbo.
#   compare.sh DIR TITLE ARTIST BPM FIRST NAME FROM COUNT [EVERY] [CROP]
# FROM, COUNT and EVERY are in half beats. CROP: part of the photo to look at, as width:height:x:y.
# CATS=1 for only one cat. Writes DIR/NAME_0.png, DIR/NAME_1.png...; the number under the cats is the beat.
set -e
here=$(cd "$(dirname "$0")" && pwd)
dir=$(cd "$1" && pwd -W 2>/dev/null || pwd); title=$2; artist=$3; bpm=$4; first=$5; name=$6; from=$7; count=$8
every=${9:-1}; crop=${10:-iw:ih:0:0}
sheet=src/tiles/pet/sheet.rs
test -f $sheet || { echo "run it from the folder of Jogakbo"; exit 1; }
if grep -q choreography_preview $sheet; then echo "$sheet still has an old preview: take it away first"; exit 1; fi
work=$dir/work_$name; rm -rf "$work"; mkdir -p "$work"
export PATH="$HOME/.cargo/bin:$PATH"

cp $sheet "$work/sheet.keep"
trap 'cp "$work/sheet.keep" $sheet' EXIT
cat "$here/preview.rs" >> $sheet
if ! JG_TITLE=$title JG_ARTIST=$artist JG_BPM=$bpm JG_FIRST=$first JG_FROM=$from JG_COUNT=$count JG_EVERY=$every \
  JG_CATS=${CATS:-3} JG_OUT=$work/cats.png cargo test choreography_preview > "$work/log.txt" 2>&1; then
  grep -E '^error|panicked' -A9 "$work/log.txt"; exit 1
fi

ffmpeg -v error -y -i "$work/cats.png" -vf "untile=1x$count" -start_number 0 "$work/c%04d.png" </dev/null
photos=$work/photos; mkdir "$photos"
for ((i = 0; i < count; i++)); do
  photo=$dir/hits/h_$(printf %04d $((from + i * every))).jpg
  test -f "$photo" || { echo "missing: $photo"; exit 1; }
  cp "$photo" "$photos/p$(printf %04d $i).jpg"
done
ffmpeg -v error -y -i "$photos/p%04d.jpg" -i "$work/c%04d.png" \
  -filter_complex "[0]crop=$crop,scale=348:-2,setsar=1[a];[1]setsar=1[b];[a][b]vstack,tile=7x4:padding=4,scale=2000:-2" \
  -start_number 0 "$dir/${name}_%d.png" </dev/null
ls "$dir/$name"_*.png
rm -rf "$work/photos" "$work"/c*.png
