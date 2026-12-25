#!/usr/bin/env bash

# HyperspaceDB Bare-Metal Compliance: auditd File Integrity Monitoring Setup Template
#
# This script sets up auditd policies to monitor unauthorized access to the database data directory
# and changes to critical system binaries to satisfy SOC 2 compliance.
#
# Usage: sudo ./setup_auditd.sh [db_data_directory]

set -euo pipefail

DB_DATA_DIR="${1:-/var/lib/hyperspacedb}"
RULES_FILE="/etc/audit/rules.d/hyperspacedb.rules"

if [ "$EUID" -ne 0 ]; then
  echo "❌ This script must be run as root or using sudo." >&2
  exit 1
fi

echo "Step 1: Installing auditd..."
if command -v apt-get >/dev/null; then
  apt-get update && apt-get install -y auditd audispd-plugins
elif command -v dnf >/dev/null; then
  dnf install -y auditd audispd-plugins
else
  echo "❌ Package manager not supported. Please install auditd manually." >&2
  exit 1
fi

echo "Step 2: Writing audit rules..."
cat << EOF > "$RULES_FILE"
# Clear existing rules
-D

# Set buffer size
-b 8192

# Action when backlog limit reached
--backlog_wait_time 60

# =============================================================================
# 1. HyperspaceDB Directory Integrity Monitoring
# =============================================================================
# Monitor write (w) and attribute (a) changes
-w ${DB_DATA_DIR} -p wa -k hyperspacedb_data
# Monitor read (r) access
-w ${DB_DATA_DIR} -p r -k hyperspacedb_read_access

# =============================================================================
# 2. System Core Binaries Monitoring (Rootkit / Tampering Protection)
# =============================================================================
-w /bin -p wa -k system_binaries
-w /sbin -p wa -k system_binaries
-w /usr/bin -p wa -k system_binaries
-w /usr/sbin -p wa -k system_binaries

# =============================================================================
# 3. Authentication & Authorization Auditing
# =============================================================================
-w /etc/passwd -p wa -k user_accounts
-w /etc/group -p wa -k user_accounts
-w /etc/shadow -p wa -k user_accounts
-w /etc/sudoers -p wa -k privilege_escalation
-w /etc/sudoers.d -p wa -k privilege_escalation
-w /etc/pam.d -p wa -k authentication_config

# =============================================================================
# 4. Kernel / System Clock Auditing
# =============================================================================
-a always,exit -F arch=b64 -S adjtimex -S settimeofday -k time_change
-a always,exit -F arch=b64 -S clock_settime -k time_change

# Make configuration immutable until system reboot (SOC 2 best practice)
# -e 2
EOF

chmod 600 "$RULES_FILE"
echo "✅ Audit rules configured: $RULES_FILE"

echo "Step 3: Loading rules and restarting auditd..."
augenrules --load
service auditd restart || systemctl restart auditd
echo "✅ auditd is running and rules are loaded."
EOF
