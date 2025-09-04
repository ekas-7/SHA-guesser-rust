#!/bin/bash

# Demo script to generate some test hashes and crack them
echo "🎯 SHA Brute Force Guesser Demo"
echo "==============================="

# Generate some test hashes
echo "Generating test hashes..."
echo

echo "SHA256 of 'hello':"
echo -n "hello" | shasum -a 256
echo

echo "SHA1 of 'test':"
echo -n "test" | shasum -a 1
echo

echo "SHA256 of 'abc':"
echo -n "abc" | shasum -a 256
echo

echo "SHA512 of '123':"
echo -n "123" | shasum -a 512
echo

echo "SHA1 of 'a1':"
echo -n "a1" | shasum -a 1
echo

echo "Now let's build and test the brute forcer..."
echo

# Build the project
cargo build --release

echo
echo "Example usage commands:"
echo "======================"
echo
echo "1. Crack 'hello' (SHA256):"
echo "   ./target/release/sha_bruteforcer -t \"2cf24dba4f21d4288094e9b54301a1b5c8e5b3066e35cb6a5a8ffe91b8e6b31a\" -a sha256 -l 5"
echo
echo "2. Crack 'test' (SHA1):"
echo "   ./target/release/sha_bruteforcer -t \"a94a8fe5ccb19ba61c4c0873d391e987982fbbd3\" -a sha1 -l 4"
echo
echo "3. Crack '123' with numbers (SHA512):"
echo "   ./target/release/sha_bruteforcer -t \"3c9909afec25354d551dae21590bb26e38d53f2173b8d3dc3eee4c047e7ab1c1eb8b85103e3be7ba613b31bb5c9c36214dc9f14a42fd7a2fdb84856bca5c44c2\" -a sha512 -l 3 --numbers"
echo
echo "4. View help:"
echo "   ./target/release/sha_bruteforcer --help"
echo
