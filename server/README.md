# PixCS server

One war that goes on, for up to 24 pilots. The game connects to it by web address, and the same address in a browser is the admin page.

## Start it

- **CasaOS:** copy this folder to the server, run `sh casaos-redeploy.sh build` in it, then import `casaos-app.yml` (App Store, Custom Install, Import).
- **Any Docker computer:** `docker compose up -d --build`
- **Without Docker:** `./pixcs-server` (Linux). Data goes to `pixcs-data`, or to the folder in `PIXCS_DATA`. `PIXCS_PORT` changes the port.

The admin password is made up at the first start. Read it with `docker logs pixcs-server`, or set your own with `PIXCS_ADMIN`.

There are three packages: the plain one for 64-bit PCs, `arm64` for a Raspberry Pi 3 or newer and other computers where `uname -m` says aarch64, and `armv7` for 32-bit systems on a Raspberry Pi 2 or newer. Everything else is the same.

## Through a Cloudflare tunnel

1. In the tunnel, add a public hostname such as `pixcs.example.com`.
2. Service: type **HTTP**, address `192.168.1.20:19981` (the computer the server runs on).
3. Players type `https://pixcs.example.com` in the game. You open the same address in a browser for the admin page.

Do not put a Cloudflare Access login or a "Managed Challenge" in front of that hostname: the game is not a browser and cannot get past it. Set a join password on the admin page instead.

At home, players can also type the number of the computer, such as `192.168.1.20`. That line is not encrypted.

## Server browser

Type the address for players from outside under Server browser on the admin page to be listed in the game under Multiplayer. The website asks your server at that address first. Under Settings you can say where the server is and write a few words about it; players see both. Empty the box to leave the list.

## Scenarios

Choose the scenario on the admin page, save, and press "Restart the server". Each scenario keeps its own war (`war-<name>.json`), so you can go back later. Every campaign of the game is there. Whoever joins plays the one that is running. A war goes on while nobody is there, unless you switch that off on the admin page. The game and the server must have the same version.

## Into the Merge

Set Mode to Into the Merge beside the scenario and press "Restart the server". Players then arrive in a lobby instead of the ready room: six duels and three fights of two against two, guns only, on the map you have chosen. Nevada is there for this mode only. The admin page lists who fights whom. The war of the scenario waits until you switch back.

## Update

Replace `pixcs-server` in this folder and run `sh casaos-redeploy.sh`. The data folder is kept.
