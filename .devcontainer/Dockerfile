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
  cargo install --locked cargo-cuprite@0.11.0 && \
  rm -rf "$CARGO_HOME/registry"
# Keep the cargo config read-only for sandboxed tools (e.g. Claude Code): an existing file
# can be protected, a missing one could be created.
RUN touch "$CARGO_HOME/config.toml"
