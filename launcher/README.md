# Cinder Launcher

Tauri 2 (Rust) and SvelteKit desktop launcher for Cinder Client. Game logic lives in `core/` (plain Rust, no UI dependencies); the app shell is in `src-tauri/` and `src/`.

## Develop

Requires Node 22 and a current stable Rust toolchain.

```
npm install
npm run tauri dev
```

## Test

```
npm test
cargo test -p cinder-core
```

See `docs/launcher/` for the design and plan.
