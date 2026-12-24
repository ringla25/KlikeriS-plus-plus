#!/bin/sh
# Alat za pripremu animacija (OpenCV je potreban samo ovde, ne u igri).
cd "$(dirname "$0")" && g++ -O3 -march=native spoji.cpp -o ../target/release/spoji -I/usr/include/opencv5 -lopencv_core -lopencv_imgproc -lopencv_imgcodecs -lopencv_video
