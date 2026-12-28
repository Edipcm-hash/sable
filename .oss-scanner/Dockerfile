# OSS Scanner build environment for Sable (https://github.com/Edipcm-hash/sable).
#
# The scanner supplies a Sable checkout as the build context; COPY . /src puts it
# inside the image. Everything an offline audit needs -- crates, debug and release
# builds, test binaries and the release CLI -- is fetched or built here, while the
# network is available. The steps follow .github/workflows/ci.yml (Linux test job).

FROM rust:1-bookworm

ENV DEBIAN_FRONTEND=noninteractive \
    RUSTFLAGS="-C force-frame-pointers=yes" \
    CFLAGS="-g -fno-omit-frame-pointer" \
    CXXFLAGS="-g -fno-omit-frame-pointer" \
    CARGO_PROFILE_RELEASE_DEBUG=2 \
    CARGO_PROFILE_RELEASE_STRIP=false \
    CARGO_PROFILE_RELEASE_LTO=false \
    CARGO_INCREMENTAL=0

RUN apt-get update && apt-get install -y --no-install-recommends \
      build-essential ca-certificates clang cmake git gnupg pkg-config python3 \
    && rm -rf /var/lib/apt/lists/*

# scanner contract: the checkout lives inside the image, at /src
COPY . /src
WORKDIR /src

# Fetch every crate (including dev-dependencies) before the network is removed.
RUN cargo fetch --locked

# From here on the image is expected to work with no Internet access.
ENV CARGO_NET_OFFLINE=true

# Debug and release builds of the library, CLI and all test targets, as CI builds them.
RUN cargo build --locked \
    && cargo build --release --locked \
    && cargo test --all-targets --locked --no-run

# Run the tests while the cache is warm. A failing test must not abort the image
# build; the audit agent decides what to run and what matters.
RUN (cargo test --all-targets --locked --no-fail-fast || echo "WARNING: cargo test --all-targets reported failures") \
    && (cargo test --doc --locked || echo "WARNING: cargo test --doc reported failures") \
    && (python3 scripts/test_me.py --binary target/release/sable || echo "WARNING: Test Me reported failures")
