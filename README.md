# homebridge-tapo

Homebridge plugin for TP-Link Tapo smart devices, powered by native Rust bindings to the [tapo](https://github.com/mihai-dinculescu/tapo) crate. Runs as a child bridge for isolation and stability.

Devices are **automatically discovered** on your local network — no manual IP configuration required.

## Supported Devices

- **Plugs** (P100, P100M, P105) — on/off control
- **Plugs with Energy Monitoring** (P110, P110M, P115) — on/off control
- **Light Bulbs** (L510, L520, L610) — on/off, brightness
- **Color Light Bulbs** (L530, L531, L535, L630) — on/off, brightness, hue, saturation, color temperature
- **Light Strips** (L900, L920, L930) — same as color bulbs
- **Power Strips** (P300, P304M, P306, P316M) — on/off control
- **Hubs** (H100) — detected but not yet controllable

## Installation

```bash
npm install -g homebridge-tapo
```

Or install via the Homebridge UI. Prebuilt binaries are included for macOS (x64, arm64) and Linux (x64, arm64, armv7; glibc 2.17 or newer, which covers Synology DSM and older Debian/RHEL releases).

## Configuration

Add the following to your Homebridge `config.json`:

```json
{
  "platforms": [
    {
      "platform": "TapoSmartHome",
      "name": "Tapo Smart Home",
      "email": "your-tplink-email@example.com",
      "password": "your-tplink-password",
      "_bridge": {
        "username": "0E:83:FD:29:58:C9",
        "port": 55197
      }
    }
  ]
}
```

### Child Bridge

To run as a child bridge (recommended), add the `_bridge` section with a unique `username` (MAC format) and `port`. This isolates the plugin in its own process.

### Options

| Option | Default | Description |
|--------|---------|-------------|
| `email` | — | TP-Link account email (required) |
| `password` | — | TP-Link account password (required) |
| `broadcastAddress` | `255.255.255.255` | Network broadcast address for discovery |
| `deviceAddresses` | `[]` | IP addresses to probe directly, for devices on another subnet/VLAN or when running in Docker without host networking |
| `discoveryTimeout` | `10` | Seconds to wait for device responses |
| `pollingInterval` | `300` | Seconds between device discovery scans (finds new/relocated devices) |
| `stateInterval` | `10` | Seconds between state polls — how quickly HomeKit reflects changes made outside of it |

### Devices not discovered?

- **Devices on another subnet/VLAN, or Homebridge in Docker:** UDP broadcasts don't cross routers. List the devices' IPs in `deviceAddresses` (and give them a DHCP reservation so the IP doesn't change):

  ```json
  "deviceAddresses": ["192.168.20.15", "192.168.20.16"]
  ```

- **"answered discovery but could not be set up" in the log:** the device was found but logging in failed. Double-check your TP-Link email/password and enable **Third-Party Compatibility** in the Tapo app (Me → Tapo Lab).

- **`HASH_MISMATCH` errors:** the email is part of the login hash, so it must match your TP-Link account exactly, including capitalization.

## Building from Source

Requires Rust 1.96 or newer (`rustup update stable`) and Node.js >= 18.

```bash
npm install
npm run build
```
