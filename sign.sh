#!/bin/bash

# Script to build and sign the process_monitor binary with entitlements

set -e

echo "🚀 Building process_monitor with endpoint-security entitlements..."

# Build the project
echo "📦 Building Rust project..."
cargo build --release

# Check if binary exists
if [ ! -f "target/release/process_monitor" ]; then
    echo "❌ Error: Binary not found at target/release/process_monitor"
    exit 1
fi

# Sign the binary with entitlements
echo "🔐 Signing binary with entitlements..."
codesign --force --options runtime --entitlements entitlements.plist --sign - target/release/process_monitor

# Verify the signing
echo "✅ Verifying code signature..."
codesign -dv target/release/process_monitor

echo "🎉 Success! process_monitor has been built and signed with endpoint-security entitlements."
echo "📍 Binary location: target/release/process_monitor"
echo "⚠️  Note: You may need to disable SIP (System Integrity Protection) to test this binary."
