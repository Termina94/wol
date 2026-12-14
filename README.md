# WOL//CTRL

A minimal Rust/Leptos Wake-on-LAN dashboard for machines on the same local network.

## Deploy with Docker Compose

```bash
docker compose up --build -d
```

The app listens on host port `3000`. Host networking is required so broadcast
Wake-on-LAN packets can reach the physical LAN. The PC registry is stored in `/data/pcs.json`
inside the persistent `wol-data` volume, so redeploys preserve configured machines.

The host running the container must be able to reach the target LAN and send
Wake-on-LAN packets. For a public deployment, put the app behind authentication
or an access-controlled private network before exposing it to the internet.

## Local development

Install the Rust WASM target, `wasm-bindgen-cli`, and `cargo-watch`, then run:

```bash
./watch.sh
```

Open <http://localhost:3000>. Local configuration is stored in `data/pcs.json`.

## Machine configuration

Use **Manage PCs** to add targets with:

- Display name
- IPv4 or IPv6 address
- MAC address

The repository starts with an empty registry. The placeholder values in the form
are examples only.
