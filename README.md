# SHA Password Brute Force Guesser

A high-performance Rust-based SHA password brute force tool that supports multiple SHA algorithms and customizable character sets.

## Features

- **Multiple SHA Algorithms**: SHA1, SHA256, SHA512
- **Flexible Character Sets**: Choose from lowercase, uppercase, numbers, and special characters
- **Multi-threaded**: Utilizes all CPU cores for maximum performance
- **Progress Tracking**: Real-time progress bars and time estimation
- **Length Range**: Support for minimum and maximum password lengths
- **Performance Optimized**: Uses Rayon for parallel processing

## Installation

```bash
# Clone or navigate to the project directory
cd rust-pass

# Build the project
cargo build --release
```

## Usage

### Basic Usage

```bash
# Crack a SHA256 hash with lowercase letters only (length 1-4)
cargo run -- --target "5e884898da28047151d0e56f8dc6292773603d0d6aabbdd62a11ef721d1542d8" --algorithm sha256 --length 4

# Crack with numbers and uppercase letters
cargo run -- --target "your_hash_here" --algorithm sha1 --length 6 --numbers --uppercase

# Include special characters
cargo run -- --target "your_hash_here" --algorithm sha512 --length 5 --numbers --uppercase --special
```

### Command Line Options

- `--target, -t`: Target hash to crack (required)
- `--algorithm, -a`: SHA algorithm (sha1, sha256, sha512) (required)
- `--length, -l`: Maximum password length (default: 6)
- `--min-length`: Minimum password length (default: 1)
- `--numbers, -n`: Include numbers (0-9)
- `--uppercase, -u`: Include uppercase letters (A-Z)
- `--special, -s`: Include special characters (!@#$%^&*()-_=+[]{}|;:',.<>?/~`)
- `--lowercase`: Include lowercase letters (a-z) - enabled by default
- `--threads`: Number of threads to use (default: auto-detect CPU cores)

### Examples

1. **Crack "hello" (SHA256)**:
   ```bash
   cargo run -- -t "2cf24dba4f21d4288094e9b54301a1b5c8e5b3066e35cb6a5a8ffe91b8e6b31a" -a sha256 -l 5
   ```

2. **Crack with all character types**:
   ```bash
   cargo run -- -t "your_hash" -a sha1 -l 4 --numbers --uppercase --special
   ```

3. **Use specific number of threads**:
   ```bash
   cargo run -- -t "your_hash" -a sha256 -l 6 --threads 8
   ```

4. **Length range (3 to 7 characters)**:
   ```bash
   cargo run -- -t "your_hash" -a sha512 --min-length 3 -l 7 --numbers
   ```

## Performance Notes

- **Exponential Growth**: Password combinations grow exponentially with length and character set size
- **Memory Usage**: The tool generates combinations in chunks to manage memory efficiently
- **Recommended Limits**: 
  - Length ≤ 6 for full character sets
  - Length ≤ 8 for numbers only
  - Length ≤ 7 for lowercase only

## Character Sets

- **Lowercase**: a-z (26 characters)
- **Uppercase**: A-Z (26 characters)  
- **Numbers**: 0-9 (10 characters)
- **Special**: !@#$%^&*()-_=+[]{}|;:',.<>?/~` (32 characters)

## Building for Release

```bash
cargo build --release
./target/release/sha_bruteforcer --help
```

## Dependencies

- `sha1`: SHA1 hashing
- `sha2`: SHA256 and SHA512 hashing
- `hex`: Hexadecimal encoding/decoding
- `rayon`: Parallel processing
- `clap`: Command-line argument parsing
- `indicatif`: Progress bars

## Security Notice

This tool is intended for:
- Educational purposes
- Password recovery of your own accounts
- Security testing with proper authorization
- Learning about cryptographic hash functions

**Do not use this tool for illegal activities or unauthorized access.**

## Example Hash Generation

To test the tool, you can generate hashes using these commands:

```bash
# SHA256 of "hello"
echo -n "hello" | shasum -a 256

# SHA1 of "test"
echo -n "test" | shasum -a 1

# SHA512 of "abc"
echo -n "abc" | shasum -a 512
```
