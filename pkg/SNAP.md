# PixCS in the Snap Store

`sh pkg/build-snap.sh` makes `dist/pixcs_<version>_amd64.snap` from the finished `.deb`.

## Try it first

```bash
sudo snap install --dangerous dist/pixcs_1.3.0_amd64.snap
```

A snap from a file does not get its connections by itself. The store version connects the first one, and joysticks need the request further down.

```bash
sudo snap connect pixcs:gpu-2404 mesa-2404:gpu-2404
```

```bash
sudo snap connect pixcs:joystick
```

```bash
snap run pixcs
```

Check: sound, full screen, a game pad, joining a server, the companion app, and that a campaign is still there after a restart. `sudo snap remove --purge pixcs` takes it off again, with its saved games.

## Publish it

1. Make an Ubuntu One account at https://login.ubuntu.com.
2. Get the upload tool, and sign in:

```bash
sudo snap install snapcraft --classic
```

```bash
snapcraft login
```

3. Take the name. It cannot be changed later.

```bash
snapcraft register pixcs
```

4. Upload to the test channel. The store checks the file and writes to you if a person has to look at it.

```bash
snapcraft upload --release=beta dist/pixcs_1.3.0_amd64.snap
```

5. On any computer: `sudo snap install pixcs --beta`. When that works, choose the stable channel for it on the Releases page at https://snapcraft.io/snaps.

## The page in the store

Fill in at https://snapcraft.io/snaps, under Listing. The name, summary, description and links come from the file.

- Category: Games
- Icon: `pkg/pixcs.png`
- Pictures, from `website/shots`: `44.png`, `pit-f4u.png`, `37.png`, `pac-dive.png`, `25.png`
- Everybody who joins a server needs the same version as the server. Snaps update by themselves, so update the server and the store on the same day.

## Ask for joysticks

Without this, players must connect joysticks themselves with `sudo snap connect pixcs:joystick`. Ask once the snap is in the store, at https://forum.snapcraft.io/c/store-requests, and use the form shown there. What to say:

- Snap: pixcs. Interface: joystick, connected automatically.
- Why: PixCS is a combat flight simulator. Players fly it with game pads, joysticks, throttles and pedals, which it reads from `/dev/input/js*`. It reads them only, and nothing leaves the computer.
- Publisher: the author of the game, https://github.com/joelvwebb/pixcs
