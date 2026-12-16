airfoilgeo is a geometric library for airfoil coordinates.  it is based the airfoil geometric manipulation code and algorithms contained in AeroSandbox.

## Goals

The goal of this project is to create a Rust crate that can be integrated into other projects, such as a CAD plugin for model aircraft design.  Additionally, the Rust crate should be created such that it can be bound to other languages such as Python or C++.  Such bindings are not an immediate priority, but the library should be designed such that they are not precluded.  

The library should include algorithms that can be used to modify the shape with disciplinary rigor. The key item to be resolved in the near term is specifying trailing edge thickness when creating an airfoil.  To be able to build an airfoil, very often some minimal trailing edge thickness must be specified, due to limits related to materials and construction.  When this is done, sections of the airfoil forward of the trailing edge may need to blended according to rigorous methods used in  aerospace computational software.

## Base Code

Use the AeroSandbox repository https://github.com/peterdsharpe/AeroSandbox as the basis for the airfoil geo implementation.  AeroSandbox already contains algorithms that modify the shape of an airfoil that have been created by authors knowledgeable in their field.  It also has algorithms to resample the airfoil coordinate points, which is helpful in CAD programs to create a smooth curve using imported coordinates.  

## License and Attribution

Our own repo should use a license consistent with AeroSandbox, and should make appropriate attribute to the original author(s).

When studying other software for algorithms, only read source code whose license is compatible with this project's MIT license (for example MIT, BSD, Apache-2.0 or public domain), and credit its authors as above. Do not read the source of copyleft-licensed software such as XFOIL (GPL); use its published documentation and papers instead, and implement methods from those descriptions in our own code. Note in the source where each ported or adapted algorithm came from.

## Features and Design

We'd like the library to have the following features:
- Loads models from both Selig and Lednicer format files
- Includes library functionality to modify the airfoil shape and resample coordinates
- Saves loaded models, allowing airfoils with altered geometry to be recorded.

Additionally, the library should contain an optional visualization component that will allow the user to browse to a file and view it on a coordinate grid. The viewer uses egui (via `eframe`), with `egui_plot` for the coordinate grid and `rfd` for the file dialog.

The library API should be equally usable by humans and AI agents: anything an agent can do with it, a person should be able to do on their own from the documentation. In practice this means descriptive names, a doc comment with an example on every public item, error messages that say what went wrong and where, and no hidden state (the same inputs always give the same results).

## Development Environment

The project builds with a standard stable Rust toolchain (cargo, clippy, rustfmt), installed locally or in a container. A devcontainer is provided as a supported option (`.devcontainer/`, an Ubuntu 24.04 Dockerfile with rustup and the viewer's GUI libraries); it is not required.

- **Local toolchain:** install Rust with rustup and run `cargo build`, `cargo test` and `cargo clippy --all-targets` from the repository root.
- **Devcontainer:** open the project in VS Code and use "Dev Containers: Reopen in Container".
- **Maintainer's setup (for Claude Code):** the maintainer works in the devcontainer, and Rust is not installed on the host. Claude Code runs on the host, so it runs build commands inside the open devcontainer with `docker exec`, using the container VS Code started. It does not install Rust on the host.
- The workspace has two crates: `crates/airfoilgeo` (the core library, no GUI dependencies) and `crates/airfoilgeo-viewer` (the optional viewer).
- In the devcontainer, the viewer displays directly on the host's X11 server: `devcontainer.json` mounts `/tmp/.X11-unix` and passes the host's `DISPLAY`. GPU passthrough is deliberately left out so the container starts on machines without the NVIDIA container toolkit; egui renders fine in software. When Claude Code starts the viewer with `docker exec`, it passes `-e DISPLAY` with the host's value.
