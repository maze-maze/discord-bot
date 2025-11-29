#!/bin/bash

# Build and run the MazeMaze Discord Bot

echo "Building MazeMaze Discord Bot..."
cargo build --release

if [ $? -eq 0 ]; then
    echo "Build successful! Starting bot..."
    RUST_LOG=info ./target/release/mazemaze-discord-bot
else
    echo "Build failed. Please check the errors above."
    exit 1
fi
