#!/bin/bash
# The GTK 4 part of framed.sh. tests/virtual.sh tests/framed4.sh
exec "$(dirname "$(readlink -f "$0")")/framed.sh" gtk4
