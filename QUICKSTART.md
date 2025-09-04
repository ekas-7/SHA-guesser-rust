# Quick Start Guide

## Build and Run

```bash
# Build the project
cargo build --release

# Run demo to see test hashes
./demo.sh

# Show help
./target/release/sha_bruteforcer --help
```

## Example Commands

### Basic Examples
```bash
# Crack SHA256 hash of "abc" (3 chars, lowercase only)
./target/release/sha_bruteforcer -t "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" -a sha256 -l 3

# Crack SHA1 hash of "a1" (2 chars, lowercase + numbers)
./target/release/sha_bruteforcer -t "f29bc91bbdab169fc0c0a326965953d11c7dff83" -a sha1 -l 2 --numbers

# Crack with all character types (be careful - this is slow!)
./target/release/sha_bruteforcer -t "your_hash" -a sha256 -l 4 --numbers --uppercase --special
```

### Performance Tips
- Start with shorter lengths (1-4 characters)
- Use minimal character sets for faster results
- For passwords 6+ characters, consider using dictionary attacks instead
- The tool uses all CPU cores automatically

### Character Set Sizes
- Lowercase only: 26 characters
- + Numbers: 36 characters  
- + Uppercase: 62 characters
- + Special chars: 94 characters

### Time Estimates (approximate)
- 4 chars, lowercase only: seconds
- 5 chars, lowercase only: minutes  
- 6 chars, lowercase only: hours
- 4 chars, all character types: hours
- 5+ chars, all character types: days/weeks

## Test the Tool
Run the demo script to see example hashes and commands:
```bash
./demo.sh
```
