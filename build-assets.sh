#!/usr/bin/env bash
# Blender 5 başsız çalışır; elle .blend tutulmaz. Çıktı assets/ altındadır.
set -euo pipefail
cd "$(dirname "$0")"
blender -b --python-exit-code 1 -P blender/altar.py
blender -b --python-exit-code 1 -P blender/dice.py
blender -b --python-exit-code 1 -P blender/demons.py
python3 tools/sfx.py
# isteğe bağlı: iblis dizisi önizlemesi renders/iblisler.png
if [ "${NECROM_PREVIEW:-0}" = 1 ]; then
  blender -b --python-exit-code 1 -P blender/preview.py
  NECROM_SET=2 blender -b --python-exit-code 1 -P blender/preview.py
fi
# isteğe bağlı: logo ve banner, brand/ altına
if [ "${NECROM_BRAND:-0}" = 1 ]; then
  blender -b --python-exit-code 1 -P blender/brand.py
  python3 tools/brand.py
fi
echo "assets ready"
