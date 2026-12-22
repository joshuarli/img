FROM oci.17166969.xyz/fleet/alpine@sha256:2d75a80170d9754876d0afe00242df944d95f78d69098c39b1651fcb5aa789c4
ADD --checksum=sha256:720a05ea4b6dbac75d19bb8fd9540e5083a429f0023aeb2bb08f19f97a1eb8dd https://mirror.17166969.xyz/current/alpine/keys/stuff-078fd572.rsa.pub /etc/apk/keys/stuff-078fd572.rsa.pub
COPY --from=oci.17166969.xyz/owned-tools@sha256:cd325e1e2ad50b6361cab193506fd569072ed7d5cdf0709fb941b918c639efcf /opt/laputa /opt/laputa
ENV PATH=$PATH:/opt/laputa/bin

ARG TARGETARCH
ARG RUSTUP_VERSION=1.29.1
ARG RUSTUP_X86_64_SHA256=331228566cc931f32cd684f9bebc5956a5e5d7394c8d5de595f196a658ab98e6
ARG RUSTUP_AARCH64_SHA256=1ddf36182ac5d1782dbeefcb9bea7f5f9412d88f4a0d5047b1564a223624e8c6

RUN apk add --no-cache --repository=https://mirror.17166969.xyz/current/alpine/v3.24/main --repository=https://mirror.17166969.xyz/current/alpine/v3.24/community \
    curl=8.23.0-r0 \
    dav1d-dev \
    libgcc=15.2.0-r5 \
    linux-headers=7.0.0-r1 \
    make=4.4.1-r4 \
    musl-dev=1.2.6-r3 \
    nasm \
    perl=5.42.3-r0 \
    pkgconf=2.5.1-r0 \
    && ln -s libgcc_s.so.1 /usr/lib/libgcc_s.so \
    && ln -s /opt/laputa/bin/clang /usr/local/bin/cc

ENV PATH="/root/.cargo/bin:$PATH" \
    CC=clang \
    CXX=clang++ \
    AR=llvm-ar \
    CXXSTDLIB=c++ \
    RUSTFLAGS="-C link-arg=-fuse-ld=mold -C target-feature=-crt-static" \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=clang \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUNNER=/usr/bin/env \
    CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=clang

COPY rust-toolchain.toml /img/rust-toolchain.toml
WORKDIR /img

RUN case "$TARGETARCH" in \
        amd64) arch=x86_64; sum=$RUSTUP_X86_64_SHA256 ;; \
        arm64) arch=aarch64; sum=$RUSTUP_AARCH64_SHA256 ;; \
        *) echo "unsupported TARGETARCH: $TARGETARCH" >&2; exit 1 ;; \
    esac \
    && init=/img/.work/tmp/rustup-init \
    && mkdir -p /img/.work/tmp \
    && wget -O "$init" "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/${arch}-unknown-linux-musl/rustup-init" \
    && echo "$sum  $init" | sha256sum -c - \
    && chmod +x "$init" \
    && "$init" -y --default-toolchain none --no-modify-path \
    && rm "$init" \
    && channel="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' rust-toolchain.toml)" \
    && test -n "$channel" \
    && rustup toolchain install "$channel" --component rust-src --component clippy

RUN case "$TARGETARCH" in \
        amd64) arch=x86_64; kache_sum=d47c5344b34366370347a831307a07fd0cc395cdf8facc390b97ab071e0640ae; engine_sum=c51daed8c621087ec737e399ece70784dc0cdda4ca9271b76ca83328fdfe4730 ;; \
        arm64) arch=aarch64; kache_sum=a1e8622143add4b81647b6073d98e985d0e22fff57cf5a583c632746946b036b; engine_sum=502ea8f9fd4587263ee6b9098fa8aca07e9a76b391759fe179309d09e98a1c61 ;; \
        *) echo "unsupported architecture: $TARGETARCH" >&2; exit 1 ;; \
    esac \
    && mkdir -p /img/.work/tmp \
    && for binary in kache kache-engine; do \
        archive="/img/.work/tmp/$binary.zip"; \
        case "$binary" in kache) sum=$kache_sum ;; *) sum=$engine_sum ;; esac; \
        wget -O "$archive" "https://github.com/joshuarli/kache/releases/download/release-88537005c6c5d90968c6064585ec51a7096093e5/${binary}-${arch}-unknown-linux-musl-static.zip"; \
        echo "$sum  $archive" | sha256sum -c - || exit 1; \
        unzip -o "$archive" -d /img/.work/tmp || exit 1; \
        mv "/img/.work/tmp/${binary}-${arch}-unknown-linux-musl-static" "/usr/local/bin/$binary" || exit 1; \
        chmod +x "/usr/local/bin/$binary"; \
        rm "$archive"; \
    done

ENV RUSTC_WRAPPER=kache
CMD ["make", "test"]
