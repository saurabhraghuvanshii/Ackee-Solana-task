#!/bin/bash

echo "🚀 Setting up BloG - Solana Blog Application"
echo "=============================================="

# Check if required tools are installed
echo "📋 Checking prerequisites..."

if ! command -v node &> /dev/null; then
    echo "❌ Node.js is not installed. Please install Node.js v16 or higher."
    exit 1
fi

if ! command -v pnpm &> /dev/null; then
    echo "📦 Installing pnpm..."
    npm install -g pnpm
fi

if ! command -v anchor &> /dev/null; then
    echo "🔧 Installing Anchor CLI..."
    cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
fi

if ! command -v solana &> /dev/null; then
    echo "🔧 Installing Solana CLI..."
    sh -c "$(curl -sSfL https://release.solana.com/stable/install)"
fi

echo "✅ Prerequisites check completed"

# Setup Solana config
echo "🔧 Setting up Solana configuration..."
solana config set --url devnet

# Check if wallet exists
if [ ! -f ~/.config/solana/id.json ]; then
    echo "💰 Creating new Solana wallet..."
    solana-keygen new --no-bip39-passphrase
fi

# Get wallet balance
BALANCE=$(solana balance)
echo "💰 Current balance: $BALANCE"

# If balance is low, airdrop some SOL
if [[ $BALANCE == *"0 SOL"* ]] || [[ $BALANCE == *"0.001"* ]]; then
    echo "💸 Airdropping SOL for development..."
    solana airdrop 2
fi

# Install anchor project dependencies
echo "📦 Installing Anchor project dependencies..."
cd anchor_project
pnpm install

# Build the program
echo "🔨 Building Solana program..."
pnpm run program:build

# Deploy the program
echo "🚀 Deploying program to devnet..."
pnpm run program:deploy

# Install frontend dependencies
echo "📦 Installing frontend dependencies..."
cd ../frontend/app
pnpm install

echo ""
echo "🎉 Setup completed successfully!"
echo ""
echo "Next steps:"
echo "1. Start the frontend: cd frontend/app && pnpm start"
echo "2. Open http://localhost:3000 in your browser"
echo "3. Connect your Phantom wallet"
echo "4. Start blogging!"
echo ""
echo "Program ID: 4NozRjJRxdm6z9ERBFjpTmbYLV17Mjc6xjs9kU2aAmRW"
echo "Blog Account: Gx7dKodSkhsbEvrXtVVECdC6a4sPb22iB3pCSmcVqBBp"
