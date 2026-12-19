# hax-5dx

Card/car editor for a Bayshore (Wangan Midnight Maximum Tune 5DX+) server.
Port of anthonyng43/hax-6rr (GPL-3.0). The 5DX+ protobuf schema in `proto/wm5.proto`
was rebuilt from Bayshore's generated `wm5.proto.js`.

## Build (Windows)
1. Install Rust (https://rustup.rs) and protoc (e.g. `choco install protoc`, or the release zip from github.com/protocolbuffers/protobuf, with `protoc` on PATH).
2. `cargo build --release` -> `target\release\hax-5dx.exe`

No local toolchain? Push this folder to a GitHub repo; the included workflow builds the exe (Actions tab -> artifact `hax-5dx`).

## Use
1. Start Bayshore (default `https://127.0.0.1:9002`).
2. Run the exe, enter the server, drop your `card.ini` on the window (or type chipId / accessCode), pick a car.
3. Tabs: Appearance (all dress-up IDs, GT wing, mini stickers), Settings (meter, BGM, name plate, frame, terminal background...), Stats / VS (title, level, tune, play count, odometer, VS stars, medals, cool/wild, smooth/rough), Items (add owned items by category and ID range), User (Maxi Gold, discarded vehicle cards).

## Limits
- No item/car name tables for 5DX+ exist in Bayshore, so everything is by numeric ID.
- Bayshore can only add owned items, never remove them.
- Bayshore ignores 0 for VS stars/medals (cannot reset to 0).
- Car tickets are not part of the 5DX+ protocol, so that 6RR feature is gone.
- Back up your Bayshore database before editing.
