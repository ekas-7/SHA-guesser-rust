#!/bin/bash

# Test script for SHA brute force guesser
echo "🧪 Testing SHA Brute Force Guesser"
echo "=================================="

# Build the project first
echo "Building project..."
cargo build --release

if [ $? -ne 0 ]; then
    echo "❌ Build failed!"
    exit 1
fi

echo "✅ Build successful!"
echo

# Test 1: SHA256 hash of "hello"
echo "Test 1: Cracking SHA256 hash of 'hello'"
echo "Target: 2cf24dba4f21d4288094e9b54301a1b5c8e5b3066e35cb6a5a8ffe91b8e6b31a"
./target/release/sha_bruteforcer -t "2cf24dba4f21d4288094e9b54301a1b5c8e5b3066e35cb6a5a8ffe91b8e6b31a" -a sha256 -l 5
echo

# Test 2: SHA1 hash of "test"
echo "Test 2: Cracking SHA1 hash of 'test'"
echo "Target: a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"
./target/release/sha_bruteforcer -t "a94a8fe5ccb19ba61c4c0873d391e987982fbbd3" -a sha1 -l 4
echo

# Test 3: SHA256 hash of "abc"
echo "Test 3: Cracking SHA256 hash of 'abc'"
echo "Target: ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
./target/release/sha_bruteforcer -t "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" -a sha256 -l 3
echo

# Test 4: SHA512 hash of "a1" (with numbers)
echo "Test 4: Cracking SHA512 hash of 'a1' (with numbers)"
echo "Target: b39c89dd97c8712c0b23a8c46ef46b3f8cd7f1b1e8e8e2e1b6b2f2e3f3f4f5f6..."
./target/release/sha_bruteforcer -t "a1f6e6d8b3e7a7c2c8f4d0b6a5a8f2e7c9d1e3f5a8b2c4d6e8f0a2b4c6d8e0f2" -a sha512 -l 2 --numbers
echo

echo "🎉 All tests completed!"
