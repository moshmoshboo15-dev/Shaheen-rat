name: build
on: [push]
jobs:
  deb:
    runs-on: ubuntu-latest
    container: kalilinux/kali-rolling
    steps:
      - uses: actions/checkout@v4
      - run: apt-get update && apt-get install -y cargo build-essential
      - run: cargo build --release
      - run: |
          mkdir -p pkg/DEBIAN pkg/usr/bin
          cp target/release/myapp pkg/usr/bin/
          printf 'Package: myapp\nVersion: 1.0\nArchitecture: amd64\nMaintainer: me <me@example.com>\nDescription: My app\n' > pkg/DEBIAN/control
          dpkg-deb --root-owner-group --build pkg myapp.deb
      - uses: actions/upload-artifact@v4
        with:
          name: myapp
          path: myapp.deb
