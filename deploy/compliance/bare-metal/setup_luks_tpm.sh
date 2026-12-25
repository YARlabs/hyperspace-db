#!/usr/bin/env bash

# HyperspaceDB Bare-Metal Compliance: LUKS2 & TPM 2.0 (Clevis) Disk Encryption Template
#
# This template is designed for On-Premise deployments on bare-metal Linux.
# It formats a storage partition with LUKS2 and binds it to the server's TPM 2.0 chip.
#
# Usage: sudo ./setup_luks_tpm.sh <device_path> [mount_point]

set -euo pipefail

# Configuration variables (can be customized)
DEVICE="${1:-}"
MOUNT_POINT="${2:-/var/lib/hyperspacedb}"
MAP_NAME="hyperspacedb_crypt"
PCR_IDS="7" # Bind to PCR 7 (Secure Boot status)

if [ "$EUID" -ne 0 ]; then
  echo "❌ This script must be run as root or using sudo." >&2
  exit 1
fi

if [ -z "$DEVICE" ]; then
  echo "Usage: $0 <device_path> [mount_point]"
  echo "Example: $0 /dev/sdb /var/lib/hyperspacedb"
  exit 1
fi

# Confirm device existence
if [ ! -b "$DEVICE" ]; then
  echo "❌ Device $DEVICE not found or is not a block device." >&2
  exit 1
fi

echo "=== HyperspaceDB On-Premise Compliance Setup: Disk Encryption ==="
echo "Target Device: $DEVICE"
echo "Mount Point:   $MOUNT_POINT"
echo "--------------------------------------------------------"
echo "⚠️ WARNING: This will destroy all data on $DEVICE."
echo "Type 'yes' to proceed:"
read -r confirmation
if [ "$confirmation" != "yes" ]; then
  echo "Aborting."
  exit 0
fi

echo "Step 1: Installing required packages..."
if command -v apt-get >/dev/null; then
  apt-get update && apt-get install -y cryptsetup clevis clevis-luks clevis-tpm2 tpm2-tools
elif command -v dnf >/dev/null; then
  dnf install -y cryptsetup clevis clevis-luks clevis-pin-tpm2 tpm2-tools
else
  echo "❌ Package manager not supported. Please install cryptsetup, clevis and tpm2 tools manually." >&2
  exit 1
fi

echo "Step 2: Formatting device with LUKS2..."
# Set up recovery password for fallback manual decryption
echo "Set a recovery passphrase for manual decryption fallback:"
cryptsetup luksFormat --type luks2 --key-size 512 --hash sha512 --pbkdf argon2id "$DEVICE"

echo "Step 3: Binding LUKS partition to TPM 2.0 (PCR ${PCR_IDS})..."
clevis luks bind -d "$DEVICE" tpm2 "{\"pcr_ids\":\"${PCR_IDS}\"}"
echo "✅ LUKS volume bound to TPM 2.0."

echo "Step 4: Opening encrypted volume..."
clevis luks unlock -d "$DEVICE" -n "$MAP_NAME"
MAP_DEVICE="/dev/mapper/${MAP_NAME}"

echo "Step 5: Creating filesystem..."
mkfs.ext4 -L hyperspacedb "$MAP_DEVICE"

echo "Step 6: Mounting filesystem..."
mkdir -p "$MOUNT_POINT"
mount "$MAP_DEVICE" "$MOUNT_POINT"

echo "Step 7: Configuring boot auto-unlock (/etc/crypttab)..."
UUID=$(blkid -s UUID -o value "$DEVICE")
if ! grep -q "$MAP_NAME" /etc/crypttab; then
  echo "${MAP_NAME} UUID=${UUID} none luks,discard,_netdev" >> /etc/crypttab
  echo "✅ Added entry to /etc/crypttab"
fi

echo "Step 8: Configuring boot auto-mount (/etc/fstab)..."
MAP_UUID=$(blkid -s UUID -o value "$MAP_DEVICE")
if ! grep -q "$MOUNT_POINT" /etc/fstab; then
  echo "UUID=${MAP_UUID} ${MOUNT_POINT} ext4 defaults,noatime,nofail,_netdev 0 2" >> /etc/fstab
  echo "✅ Added entry to /etc/fstab"
fi

echo "Step 9: Regenerating Initramfs..."
if command -v update-initramfs >/dev/null 2>&1; then
  update-initramfs -u -k all
elif command -v dracut >/dev/null 2>&1; then
  dracut -f --regenerate-all
fi

echo "🎉 Disk encryption setup complete."
