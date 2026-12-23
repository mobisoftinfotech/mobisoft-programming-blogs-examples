#!/usr/bin/env bash
# Start the demo from any directory: ./run.sh  ->  http://localhost:5173
set -euo pipefail
cd "$(dirname "$0")"
[ -f ../pkg/pii_shield.js ] || ../scripts/build-wasm.sh
[ -d node_modules ] || npm install
[ -f .env ] || { cp .env.example .env; echo "Created .env. Add OPENAI_API_KEY to use OpenAI; starting with the mock model."; }
exec npm run dev -- --port 5173 --strictPort --open
