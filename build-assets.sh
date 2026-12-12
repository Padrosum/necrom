#!/usr/bin/env bash
# Blender 5 başsız çalışır; elle .blend tutulmaz. Çıktı assets/ altındadır.
set -euo pipefail
cd "$(dirname "$0")"
blender -b --python-exit-code 1 -P blender/altar.py
blender -b --python-exit-code 1 -P blender/dice.py
blender -b --python-exit-code 1 -P blender/demons.py
python3 tools/sfx.py
# isteğe bağlı: iblis dizisi önizlemesi renders/iblisler.png
[ "${PDDL_PREVIEW:-0}" = 1 ] && blender -b --python-exit-code 1 -P blender/preview.py
echo "assets ready"
