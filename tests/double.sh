#!/bin/bash
# The browser part of framed.sh at double size, as on a screen with many dots: windows are larger there, and panels lie over their
# edges. tests/virtual.sh tests/double.sh. Any other part runs that way with: tests/virtual.sh env GDK_SCALE=2 bash tests/X.sh
export GDK_SCALE=2; exec "$(dirname "$(readlink -f "$0")")/framed.sh" web
