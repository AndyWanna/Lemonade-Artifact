# Lemonade artifact (ASPLOS'27) -- everything except Vitis HLS.
#
#   docker build -t lemonade-ae .                 (about 1-2 h: builds LLVM/MLIR for ScaleHLS)
#   docker run --rm -it -v $PWD/runs:/artifact/runs lemonade-ae
#
# Vitis HLS 2024.1 is proprietary and is not in the image. To synthesise and
# to run the functional check by C simulation, mount an existing install and
# name it, e.g.
#   docker run ... -v /opt/Xilinx:/opt/Xilinx:ro -e XILINX_VITIS_HLS=/opt/Xilinx/Vitis_HLS/2024.1 ...
# Everything else (learning, MLIR -> HLS C++, the g++ form of the functional
# check) runs in the image as is.

FROM ubuntu:22.04@sha256:f8094bc50f643efc04935a4bc01e4050c7e117cfaefc6653c8215aa876f7762f

ARG JOBS=8
ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential ca-certificates cmake curl git ninja-build pkg-config time xz-utils \
        clang-14 lld-14 libclang-14-dev libgmp-dev \
        python3 python3-pip \
    && ln -sf /usr/bin/clang-14 /usr/bin/clang && ln -sf /usr/bin/clang++-14 /usr/bin/clang++ \
    && ln -sf /usr/bin/ld.lld-14 /usr/bin/ld.lld && ln -sf /usr/bin/lld-14 /usr/bin/lld \
    && rm -rf /var/lib/apt/lists/*

RUN pip3 install --no-cache-dir numpy==1.26.4 pandas==2.2.2 matplotlib==3.8.4 jinja2==3.1.4

# Rust, pinned
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:$PATH
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain 1.90.0

# isl 0.27 (polyhedral library Lemonade binds to)
RUN curl -sSfL https://libisl.sourceforge.io/isl-0.27.tar.xz -o /tmp/isl.tar.xz \
    && tar -xf /tmp/isl.tar.xz -C /tmp && cd /tmp/isl-0.27 \
    && ./configure --prefix=/opt/isl --with-int=gmp && make -j${JOBS} && make install \
    && rm -rf /tmp/isl*

# open-source ap_int headers, for the g++ form of the functional check
RUN git clone https://github.com/Xilinx/HLS_arbitrary_Precision_Types.git /opt/ap_types \
    && git -C /opt/ap_types checkout 200a9aecaadf471592558540dc5a88256cbf880f

# ScaleHLS + Polygeist, pinned and patched
COPY patches/scalehls /tmp/scalehls-patches
# ScaleHLS's .gitmodules use SSH URLs; the image has no ssh, so fetch over HTTPS
RUN git config --global url."https://github.com/".insteadOf "git@github.com:" \
    && git clone https://github.com/hanchenye/scalehls.git /opt/scalehls && cd /opt/scalehls \
    && git checkout b69f334c \
    && git submodule update --init --recursive \
    && git -C polygeist checkout 737290e9c8fc87473a101472ea66b2e0e33634d2 \
    && git -C polygeist submodule update --init --recursive \
    && git apply /tmp/scalehls-patches/0001-scf-iter-args-to-memref-pass.patch \
    && git apply /tmp/scalehls-patches/0002-funcpreprocess-null-check-and-dse-seed.patch
RUN mkdir -p /opt/scalehls/build && cd /opt/scalehls/build \
    && cmake -G Ninja ../polygeist/llvm-project/llvm \
        -DLLVM_ENABLE_PROJECTS="mlir;clang" \
        -DLLVM_EXTERNAL_PROJECTS=scalehls -DLLVM_EXTERNAL_SCALEHLS_SOURCE_DIR=/opt/scalehls \
        -DLLVM_TARGETS_TO_BUILD=host -DLLVM_ENABLE_ASSERTIONS=ON -DCMAKE_BUILD_TYPE=Release \
        -DLLVM_USE_LINKER=lld -DCMAKE_C_COMPILER=clang -DCMAKE_CXX_COMPILER=clang++ \
        -DLLVM_PARALLEL_LINK_JOBS=2 \
    && ninja -j${JOBS} scalehls-opt scalehls-translate clang mlir-opt \
    && mkdir -p /opt/scalehls/polygeist/build && cd /opt/scalehls/polygeist/build \
    && cmake -G Ninja .. \
        -DMLIR_DIR=/opt/scalehls/build/lib/cmake/mlir -DCLANG_DIR=/opt/scalehls/build/lib/cmake/clang \
        -DLLVM_ENABLE_ASSERTIONS=ON -DCMAKE_BUILD_TYPE=Release \
        -DLLVM_USE_LINKER=lld -DCMAKE_C_COMPILER=clang -DCMAKE_CXX_COMPILER=clang++ \
    && ninja -j${JOBS} cgeist polygeist-opt

ENV PATH=/opt/scalehls/build/bin:/opt/scalehls/polygeist/build/bin:$PATH \
    ISL_PREFIX=/opt/isl \
    LIBCLANG_PATH=/usr/lib/llvm-14/lib \
    AP_INCLUDE=/opt/ap_types/include

# Lemonade. The isl-rs crate (via babble-macros) builds its own isl with autotools.
# (plus what a mounted Vitis HLS needs on Ubuntu 22.04, even in batch mode:
# libtinfo5, the X11 client libraries and a UTF-8 locale)
RUN apt-get update && apt-get install -y --no-install-recommends autoconf automake libtool \
        libtinfo5 libncurses5 locales libx11-6 libxext6 libxrender1 libxtst6 libxi6 \
    && sed -i 's/^# *en_US.UTF-8/en_US.UTF-8/' /etc/locale.gen && locale-gen \
    && rm -rf /var/lib/apt/lists/*
ENV LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8
COPY . /artifact
WORKDIR /artifact
# crates are fetched at the versions pinned in Cargo.lock
RUN cd /artifact/src/babble && cargo build --release --locked --bin hls_mlir --bin hls_babble \
        --bin hls_no_pla_1 --bin hls_no_pla_2
RUN echo "export CLANG_RESOURCE_DIR=$(ls -d /opt/scalehls/build/lib/clang/*/include)" >> /etc/profile.d/lemonade.sh \
    && echo 'if [ -n "$XILINX_VITIS_HLS" ]; then export PATH="$XILINX_VITIS_HLS/bin:$PATH"; fi' >> /etc/profile.d/lemonade.sh
ENV BASH_ENV=/etc/profile.d/lemonade.sh

CMD ["bash", "-l"]
