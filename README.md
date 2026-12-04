# pepys
An ONVIF server for the Raspberry Pi Camera. Pronounced 'peeps'.

## Requirements

### Pi Camera Adapter

* [MediaMTX](https://github.com/bluenviron/mediamtx/releases) (`linux_armv6` for the Pi Zero W), installed on the `PATH`.

pepys writes the MediaMTX configuration to a temporary file at start up, logs its name, and passes it to MediaMTX as `${config}`.

### Test Camera Adapter

* The Live555rtsp server.

To install on a Mac `brew install openrtsp`

To install on Linux `sudo apt-get install livemedia-utils`

## Continuous Integration
![Builds](https://github.com/martin-cowie/pepys/actions/workflows/rust.yml/badge.svg)

## Cross compiling for the Raspberry Pi Zero W

Add the target once:

    rustup target add arm-unknown-linux-musleabihf

Then build:

    cargo pi

The statically linked binary is written to `target/arm-unknown-linux-musleabihf/release/pepys`. No external cross toolchain is needed.
