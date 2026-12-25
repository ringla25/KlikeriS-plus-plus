# Okruzenje za pravljenje paketa: SDL3 za Linux sa starijim glibc-om i sve za Windows verziju.
FROM ubuntu:22.04
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl xz-utils unzip make ninja-build cmake gcc g++ pkg-config python3 patchelf \
  libasound2-dev libpulse-dev libpipewire-0.3-dev libdbus-1-dev libibus-1.0-dev libudev-dev libx11-dev libxext-dev libxrandr-dev libxcursor-dev libxfixes-dev libxi-dev libxss-dev libxtst-dev \
  libxkbcommon-dev libdrm-dev libgbm-dev libgl1-mesa-dev libgles2-mesa-dev libegl1-mesa-dev libwayland-dev libdecor-0-dev \
  gcc-mingw-w64-x86-64 nsis && rm -rf /var/lib/apt/lists/*
ARG SDL=3.4.22
RUN mkdir -p /s /izlaz && cd /s && curl -fsSL https://github.com/libsdl-org/SDL/releases/download/release-$SDL/SDL3-$SDL.tar.gz | tar xz \
  && cmake -S SDL3-$SDL -B b -G Ninja -DCMAKE_BUILD_TYPE=Release -DSDL_STATIC=OFF -DSDL_TESTS=OFF -DSDL_EXAMPLES=OFF -DSDL_INSTALL_TESTS=OFF && cmake --build b -j4 \
  && cp -L b/libSDL3.so.0 /izlaz/ && strip /izlaz/libSDL3.so.0 && cp SDL3-$SDL/LICENSE.txt /izlaz/SDL3-licenca.txt \
  && curl -fsSL https://github.com/libsdl-org/SDL/releases/download/release-$SDL/SDL3-devel-$SDL-mingw.tar.gz | tar xz \
  && cp SDL3-$SDL/x86_64-w64-mingw32/bin/SDL3.dll SDL3-$SDL/x86_64-w64-mingw32/lib/libSDL3.dll.a /izlaz/
