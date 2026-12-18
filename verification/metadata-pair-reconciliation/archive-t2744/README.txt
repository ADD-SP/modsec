sha=4bff7b2dfb254bfbd2fd28c54f1949606c565c62
pkg-config --modversion modsecurity
3.0.17
g++ --version
g++ (Debian 14.2.0-19) 14.2.0
commands:
g++ -std=c++17 /tmp/t2744/native.cpp -o /tmp/t2744/native $(pkg-config --cflags --libs modsecurity)
cargo run --manifest-path /tmp/t2744/Cargo.toml
for f in /tmp/t2744/cases/*; do /tmp/t2744/native "$f"; done
