#!/usr/bin/env bash
iso_name="nova"
iso_label="NOVA_$(date +%Y%m)"
iso_publisher="NOVA OS"
iso_application="NOVA OS AMD x86_64"
iso_version="0.1.0-dev"
install_dir="nova"
buildmodes=('iso')
bootmodes=('uefi.systemd-boot')
arch="x86_64"
pacman_conf="pacman.conf"
airootfs_image_type="squashfs"
