# KiCad (kicad-cli, the symbol and footprint libraries) on Debian trixie. The version is fixed:
# royalblue54l_feather/original.net is compared with what this kicad-cli exports.
FROM kicad/kicad:10.0.8

ENV LANG=C.UTF-8
ENV LC_CTYPE=C.UTF-8
ENV PYTHONIOENCODING=utf-8

# The image's default user is `kicad`; the devcontainer runs as root.
USER root
SHELL ["/bin/bash", "-c"]

RUN \
  apt-get update && \
  apt-get install -y -q --no-install-recommends \
    build-essential \
    ca-certificates \
    curl \
    libngspice0 \
    ngspice \
    nodejs \
    npm \
    python3-venv \
    verilator \
  && \
# clean up
  apt-get clean && \
  rm -rf /var/lib/apt/lists/*

# Rust, installed where the rust images put it.
ENV RUSTUP_HOME=/usr/local/rustup
ENV CARGO_HOME=/usr/local/cargo
ENV PATH=/usr/local/cargo/bin:$PATH
RUN \
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | \
    sh -s -- -y --no-modify-path --profile minimal --default-toolchain stable \
      --component rustfmt,clippy,rust-analyzer && \
  chmod -R a+w "$RUSTUP_HOME" "$CARGO_HOME"

# Renderers of the schematic drawings, in the versions that the documentation of cuprite_wire names.
# netlistsvg is for the circuits that netlist2svg fails on.
RUN \
  npm install -g @johnnycubides/netlist2svg@1.2.1 netlistsvg@1.0.2 && \
  npm cache clean --force

# Let the ngspice CLI work where /tmp is read-only (see tmpfile_shim.c).
# The wrapper preloads the shim for ngspice only, not for every process.
COPY tmpfile_shim.c /tmp/tmpfile_shim.c
RUN \
  gcc -shared -fPIC -O2 -o /usr/local/lib/libtmpfile_shim.so /tmp/tmpfile_shim.c && \
  rm /tmp/tmpfile_shim.c && \
  printf '%s\n' \
    '#!/bin/sh' \
    'LD_PRELOAD="/usr/local/lib/libtmpfile_shim.so${LD_PRELOAD:+:$LD_PRELOAD}" exec /usr/bin/ngspice "$@"' \
    > /usr/local/bin/ngspice && \
  chmod +x /usr/local/bin/ngspice

# `cargo cuprite check-footprints`; the same version as cuprite_wire in Cargo.toml.
RUN \
  cargo install --locked cargo-cuprite@0.13.0 && \
  rm -rf "$CARGO_HOME/registry"

# To build a demo for a browser with cuprite_wire_web: Emscripten, the source of ngspice (the version
# of libngspice0 above) and Rust's target. The versions are those of the devcontainer of cuprite_wire,
# whose tools/build_ngspice_wasm.sh makes libngspice.a from /opt/ngspice-src.
# emsdk unpacks its archives as root, which fails to keep their owners: TAR_OPTIONS stops it trying.
# `node` stays Debian's; emcc uses the one that emsdk installs.
ENV EMSDK=/opt/emsdk
ARG EMSDK_VERSION=7.0.1
ARG NGSPICE_VERSION=44.2
ARG NGSPICE_SHA256=e7dadfb7bd5474fd22409c1e5a67acdec19f77e597df68e17c5549bc1390d7fd
RUN \
  set -o pipefail && \
  mkdir -p "$EMSDK" /opt/ngspice-src && \
  curl -sSfL "https://github.com/emscripten-core/emsdk/archive/refs/tags/$EMSDK_VERSION.tar.gz" | \
    tar -xz -C "$EMSDK" --strip-components 1 --no-same-owner && \
  TAR_OPTIONS=--no-same-owner "$EMSDK/emsdk" install "$EMSDK_VERSION" && \
  "$EMSDK/emsdk" activate "$EMSDK_VERSION" && \
  rm -rf "$EMSDK/downloads" && \
  curl -sSfL -o /tmp/ngspice.tar.gz \
    "https://downloads.sourceforge.net/project/ngspice/ng-spice-rework/old-releases/$NGSPICE_VERSION/ngspice-$NGSPICE_VERSION.tar.gz" && \
  echo "$NGSPICE_SHA256  /tmp/ngspice.tar.gz" | sha256sum -c - && \
  tar -xzf /tmp/ngspice.tar.gz -C /opt/ngspice-src --strip-components 1 --no-same-owner && \
  rm /tmp/ngspice.tar.gz && \
  rustup target add wasm32-unknown-emscripten && \
  chmod -R a+w "$RUSTUP_HOME"
ENV EM_CONFIG=/opt/emsdk/.emscripten
ENV PATH=$PATH:/opt/emsdk/upstream/emscripten

# Keep the cargo config read-only for sandboxed tools (e.g. Claude Code): an existing file
# can be protected, a missing one could be created.
RUN touch "$CARGO_HOME/config.toml"
