# BloG - Solana Blog Application

A decentralized blog application built on Solana blockchain using Anchor framework and React.

## Features

- 🚀 Create, edit, and delete blog posts
- 👤 User profiles with avatars
- 💰 Solana wallet integration
- 🎨 Modern UI with Tailwind CSS
- ⚡ Real-time updates

## Project Structure

```
program-saurabhraghuvanshii/
├── anchor_project/          # Solana program (Anchor)
│   ├── programs/
│   │   └── blog-sol/        # Main program code
│   ├── tests/               # Program tests
│   └── migrations/          # Deployment scripts
└── frontend/                # React frontend
    └── app/
        ├── src/
        │   ├── components/  # React components
        │   ├── context/     # React context & functions
        │   ├── pages/       # Page components
        │   └── functions/   # Utility functions
        └── public/          # Static assets
```

## Prerequisites

- Node.js (v16 or higher)
- Rust (latest stable)
- Solana CLI tools
- Anchor CLI
- Phantom Wallet (browser extension)

## Setup Instructions

### 1. Install Dependencies

```bash
# Install Anchor CLI
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force

# Install Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"

# Verify installations
anchor --version
solana --version
```

### 2. Setup Solana Wallet

```bash
# Create a new keypair (if you don't have one)
solana-keygen new

# Set to devnet
solana config set --url devnet

# Get some devnet SOL
solana airdrop 2
```

### 3. Build and Deploy the Program

```bash
# Navigate to anchor project
cd anchor_project

# Install dependencies
pnpm install

# Build the program
pnpm run program:build

# Deploy to devnet
pnpm run program:deploy
```

### 4. Setup Frontend

```bash
# Navigate to frontend
cd frontend/app

# Install dependencies
pnpm install

# Start development server
pnpm start
```

## Usage

1. Open your browser and navigate to `http://localhost:3000`
2. Connect your Phantom wallet
3. Create your first blog post!
4. Edit your profile and start blogging

## Development

### Program Development

- Program code is in `anchor_project/programs/blog-sol/src/lib.rs`
- Tests are in `anchor_project/tests/`
- Update program: `anchor build && anchor deploy`

### Frontend Development

- Main app component: `frontend/app/src/App.tsx`
- Dashboard: `frontend/app/src/pages/dashboard.tsx`
- Context: `frontend/app/src/context/Blog.tsx`

### Key Files

- **Program ID**: `4NozRjJRxdm6z9ERBFjpTmbYLV17Mjc6xjs9kU2aAmRW`
- **Blog Account**: `Gx7dKodSkhsbEvrXtVVECdC6a4sPb22iB3pCSmcVqBBp`
- **IDL**: `frontend/app/src/idl.json`

## Troubleshooting

### Common Issues

1. **Wallet Connection Failed**

   - Make sure Phantom wallet is installed
   - Check if you're on devnet
   - Ensure you have SOL in your wallet

2. **Build Errors**

   - Run `anchor clean` and rebuild
   - Check Rust and Anchor versions
   - Verify all dependencies are installed

3. **Deployment Issues**
   - Check your Solana config: `solana config get`
   - Ensure you have enough SOL: `solana balance`
   - Try switching networks: `solana config set --url devnet`

### Reset Development Environment

```bash
# Clean anchor build
cd anchor_project
anchor clean

# Clean frontend
cd frontend/app
rm -rf node_modules
pnpm install

# Rebuild everything
cd ../../anchor_project
anchor build
anchor deploy
```

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Test thoroughly
5. Submit a pull request

## License

MIT License - see LICENSE file for details
