#!/bin/sh
# both.sh name seconds: boot build/name.adf as an A500 and as an A1200, side by side in build/name.png
cd "$(dirname "$0")/.."
python tools/uae.py "build/$1.adf" --seconds "$2" --out "build/$1-ocs" &
python tools/uae.py "build/$1.adf" --aga --seconds "$2" --out "build/$1-aga" &
wait
python -c "
import sys
from PIL import Image
o=Image.new('RGB',(1440,568))
for j,n in enumerate(['ocs','aga']): o.paste(Image.open(f'build/$1-{n}.png').convert('RGB').crop((0,0,720,568)),(j*720,0))
o.save('build/$1.png')"
