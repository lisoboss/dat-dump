# dat-dump

## Data

- https://github.com/Loyalsoldier/v2ray-rules-dat
- https://github.com/Loyalsoldier/geoip

## Build

```bash
make init
make dump-dat
```

## Usage

```bash
cargo r -- --ip-path ../deploy/share/geoip.dat --site-path ../deploy/share/geosite.dat --out-path ../deploy/share/
```
