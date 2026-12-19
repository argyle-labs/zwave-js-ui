# Z-Wave JS UI on Docker (USB controller passthrough)

A standalone deployment: Z-Wave JS UI in a **Docker** container (Podman works
the same with `podman compose`), driving a USB Z-Wave controller and exposing
both a web UI and the Z-Wave JS websocket server for Home Assistant. Nothing
here needs orca.

> Placeholders: `<docker-host>` = the machine running Docker with the
> controller plugged in, `<ip>` = its LAN address, `<stack-dir>` = the
> directory holding `compose.yml`, `<tz>` = your time zone (e.g. `Etc/UTC`).

- **Ports**: 8091 (web UI), 3000 (Z-Wave JS websocket server for the HA integration)
- **Image**: `zwavejs/zwave-js-ui:11.25.2`, pinned by digest
- **Footprint**: 1 GiB memory limit
- **Hardware**: a USB Z-Wave controller (Aeotec Z-Stick, Zooz ZST10/ZST39, etc.)
  on `<docker-host>`, passed into the container as `/dev/ttyACM0`
- **Data**: one named volume on `<docker-host>`'s local disk, mounted at
  `/usr/src/app/store`. Never put it on an NFS/SMB mount; it holds the network
  keys and node cache.

---

## Step 1 — Identify the controller on the host

```bash
ls -l /dev/serial/by-id/          # find the controller's stable path
```

Use the `/dev/serial/by-id/...` path in the compose file — a bare
`/dev/ttyACM0` can renumber across reboots. USB ACM devices are character
major 166.

## Step 2 — Write the compose file

`<stack-dir>/compose.yml`:

```yaml
services:
  zwave-js-ui:
    image: zwavejs/zwave-js-ui:11.25.2@sha256:ac4874a3cbea61c0c60002a8fd8ae05104cc8eb2eae91aa05bd184972aa06853
    container_name: zwave-js-ui
    restart: unless-stopped
    stop_signal: SIGINT
    ports:
      - "<ip>:8091:8091/tcp"
      - "<ip>:3000:3000/tcp"
    volumes:
      - zwave-js-ui-store:/usr/src/app/store
    devices:
      - /dev/serial/by-id/<controller>:/dev/ttyACM0
    environment:
      TZ: <tz>
    mem_limit: 1g
    logging:
      driver: json-file
      options:
        max-size: "10m"
        max-file: "3"

volumes:
  zwave-js-ui-store:
```

`stop_signal: SIGINT` lets Z-Wave JS close the serial port and flush its cache
on shutdown.

## Step 3 — Start + configure

```bash
cd <stack-dir>
docker compose up -d
```

Open **http://<ip>:8091** → *Settings*:

- **Z-Wave** → *Serial Port* `/dev/ttyACM0`; generate (or restore) the S0/S2
  security keys and save them somewhere safe.
- **Home Assistant** → enable *WS Server* on port `3000`.

In Home Assistant, add the *Z-Wave* integration with `ws://<ip>:3000`.

## Backup & restore

The store volume is the whole service state, including the network keys. Stop
the container for a clean copy:

```bash
docker compose stop zwave-js-ui
docker run --rm -v zwave-js-ui-store:/s -v "$PWD":/out alpine \
  tar czf /out/zwave_$(date +%Y%m%d).tar.gz -C /s .
docker compose start zwave-js-ui
```

## With orca

`orca service.deploy zwave-js-ui --runtime docker` renders the image, both
published ports (bound to the instance's `lan_v4` address), and the `store`
named volume. orca's deploy spec does not yet carry the controller device,
`TZ`, the memory limit, the stop signal, or the log caps above; the serial port
and keys are set in the UI as in Step 3.

## Troubleshooting

**`/dev/ttyACM0` missing in the container** — confirm the host path exists
(`ls -l /dev/serial/by-id/`) and that the `devices:` entry names it.

**Controller won't start / "port in use"** — only one process may hold the
serial port; stop any other Z-Wave stack (an old container, a Home Assistant
add-on) using it.

**HA can't connect** — confirm port 3000 is published
(`docker compose port zwave-js-ui 3000`) and the *WS Server* is enabled.
