#!/usr/bin/env bash

# Private Root CA & mTLS Certificate Generation Script
#
# Generates a private Root CA, a server TLS certificate, and client SDK TLS certificates.
# Used for securing database endpoints (gRPC, HTTP) with Mutual TLS (mTLS).
#
# Usage: ./generate_certs.sh [output_directory]

set -euo pipefail

OUT_DIR="${1:-./certs}"
DAYS_VALID_CA=3650
DAYS_VALID_CERT=365

echo "Step 1: Preparing certs output directory..."
mkdir -p "$OUT_DIR"
chmod 700 "$OUT_DIR"
cd "$OUT_DIR"

echo "Step 2: Generating Root CA private key and certificate..."
openssl genrsa -out ca.key 4096
openssl req -x509 -new -nodes -key ca.key -sha256 -days "$DAYS_VALID_CA" \
  -subj "/CN=HyperspaceDB Private Root CA/O=OnPremise Org" -out ca.crt
chmod 400 ca.key
chmod 444 ca.crt

echo "Step 3: Generating Server private key and CSR..."
openssl genrsa -out server.key 2048
openssl req -new -key server.key -subj "/CN=db.hyperspace.local/O=OnPremise Org" -out server.csr

# SAN Extension file
cat << EOF > server_ext.cnf
authorityKeyIdentifier=keyid,issuer
basicConstraints=CA:FALSE
keyUsage = digitalSignature, nonRepudiation, keyEncipherment, dataEncipherment
subjectAltName = @alt_names

[alt_names]
DNS.1 = db.hyperspace.local
DNS.2 = localhost
IP.1 = 127.0.0.1
EOF

echo "Step 4: Signing Server certificate..."
openssl x509 -req -in server.csr -CA ca.crt -CAkey ca.key -CAcreateserial \
  -out server.crt -days "$DAYS_VALID_CERT" -sha256 -extfile server_ext.cnf
chmod 400 server.key
chmod 444 server.crt
rm -f server.csr server_ext.cnf

echo "Step 5: Generating Client private key and CSR..."
openssl genrsa -out client.key 2048
openssl req -new -key client.key -subj "/CN=hyperspace-client-sdk/O=OnPremise Org" -out client.csr

# Client extension configuration
cat << EOF > client_ext.cnf
authorityKeyIdentifier=keyid,issuer
basicConstraints=CA:FALSE
keyUsage = digitalSignature, keyEncipherment
extendedKeyUsage = clientAuth
EOF

echo "Step 6: Signing Client certificate..."
openssl x509 -req -in client.csr -CA ca.crt -CAkey ca.key \
  -out client.crt -days "$DAYS_VALID_CERT" -sha256 -extfile client_ext.cnf
chmod 400 client.key
chmod 444 client.crt
rm -f client.csr client_ext.cnf ca.srl

echo "🎉 Certificate generation complete!"
ls -la
