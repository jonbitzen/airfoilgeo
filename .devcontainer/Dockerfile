FROM ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential ca-certificates curl git pkg-config \
        # viewer: rfd's GTK3 file dialog
        libgtk-3-dev \
        # viewer: eframe/winit windowing and OpenGL
        libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libx11-dev libxcursor-dev \
        libxrandr-dev libxi-dev libgl1-mesa-dev libegl1-mesa-dev \
    && rm -rf /var/lib/apt/lists/*

# The ubuntu:24.04 image already has an "ubuntu" user with uid 1000.
USER ubuntu
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
        | sh -s -- -y --profile minimal --component clippy,rustfmt,rust-src
ENV PATH="/home/ubuntu/.cargo/bin:${PATH}"
