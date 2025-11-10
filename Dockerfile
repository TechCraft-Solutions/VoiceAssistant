FROM archlinux/archlinux:latest AS builder

ENV NVM_DIR="/root/.nvm"

RUN pacman -Sy --noconfirm archlinux-keyring && \
  pacman-key --init && \
  pacman-key --populate archlinux && \
  pacman -Syu --noconfirm

RUN pacman -S --noconfirm \
  base-devel clang llvm curl wget pkgconf webkit2gtk-4.1 gtk3 \
  glib2 gstreamer gst-plugins-base alsa-lib libpulse openssl \
  librsvg patchelf libappindicator-gtk3 speech-dispatcher glfw \
  glu vosk-api xdg-utils fuse2 \
  aarch64-linux-gnu-gcc aarch64-linux-gnu-binutils \
  && rm -rf /var/cache/pacman/pkg/*

RUN curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.40.3/install.sh | bash && \
  . "$NVM_DIR/nvm.sh" && \
  nvm install 22 && \
  nvm use 22 && \
  npm install -g pnpm

ENV NODE_VERSION=22
ENV PATH="$NVM_DIR/versions/node/v${NODE_VERSION}.*/bin:$PATH"

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y \
  --default-toolchain stable \
  && /root/.cargo/bin/rustup target add aarch64-unknown-linux-gnu
ENV PATH="/root/.cargo/bin:$PATH"

RUN cargo install cross --git https://github.com/cross-rs/cross

ENV PKG_CONFIG_ALLOW_CROSS=1
ENV PKG_CONFIG_SYSROOT_DIR="/"
ENV CC_aarch64-unknown-linux-gnu="aarch64-linux-gnu-gcc"
ENV CXX_aarch64-unknown-linux-gnu="aarch64-linux-gnu-g++"
ENV AR_aarch64-unknown-linux-gnu="aarch64-linux-gnu-ar"
ENV RANLIB_aarch64-unknown-linux-gnu="aarch64-linux-gnu-ranlib"
ENV OPENSSL_NO_PKG_CONFIG=1
ENV OPENSSL_STATIC=1
ENV OPENSSL_DIR="/usr"

WORKDIR /app

COPY package.json pnpm-lock.yaml ./
RUN . "$NVM_DIR/nvm.sh" && pnpm install --frozen-lockfile

COPY . .

RUN . "$NVM_DIR/nvm.sh" && pnpm tauri build --target aarch64-unknown-linux-gnu --bundles appimage
