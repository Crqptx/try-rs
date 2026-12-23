This is a Blood package (`package.blood` + `.blood` files).
Run `blood guide` for syntax/laws, `blood guide std` for typed stdlib signatures, and `blood guide list` for all topics.
Run `blood check` and `blood test` after edits (both auto-sync disk).
Release build: `blood build --release --opt=z --lto=full -o try-rs-blood.exe` (default release uses -O3/no LTO and is ~26% larger).
