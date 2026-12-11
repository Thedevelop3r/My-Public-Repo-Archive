# Encryptor

A web application for securely encrypting and managing environment variables. Encrypt your secrets with a password-protected key and export them in multiple formats.

## Features

- **Encrypt Secrets** - Securely encrypt environment variables using AES-256-CBC encryption
- **Password Protection** - Lock your encryption key with a strong password (min 8 characters)
- **Export Options** - Export encrypted variables as `.env` or JSON format
- **Decrypt on Demand** - View decrypted values when needed with your password

## Getting Started

### Prerequisites

- Node.js and npm/yarn

### Installation

```bash
yarn install
```

### Development

```bash
yarn dev
```

Open [http://localhost:3000](http://localhost:3000) to use the application.

### Production

```bash
yarn build
yarn start
```

## Demo

Live demo: [https://encryptor-ten.vercel.app](https://encryptor-ten.vercel.app)

## Tech Stack

- Next.js 13
- React 18
- Tailwind CSS
- Node.js Crypto API
