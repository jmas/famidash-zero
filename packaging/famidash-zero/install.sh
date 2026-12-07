#!/bin/sh
# Installs a locally built famidash-zero on a device, for development.
set -eu
src=${1:-build/famidash-zero_1.0.0_arm64.deb}
sudo dpkg -i "$src" || sudo apt-get -f install -y
