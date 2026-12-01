# Not generated. repo.nix lists this file as unmanaged: golden-service builds
# one binary, and this image also carries the wasm client bundle.
FROM rust:1.100.1 AS build
ARG BINARYEN_VERSION=133
ARG WASM_BINDGEN_VERSION=0.2.130
RUN apt-get update \
 && apt-get install -y --no-install-recommends brotli \
 && rm -rf /var/lib/apt/lists/*
RUN arch=$(uname -m | sed 's/arm64/aarch64/') \
 && curl -sSfL "https://github.com/WebAssembly/binaryen/releases/download/version_${BINARYEN_VERSION}/binaryen-version_${BINARYEN_VERSION}-${arch}-linux.tar.gz" \
  | tar -xz -C /opt \
 && ln -s /opt/binaryen-version_${BINARYEN_VERSION}/bin/wasm-opt /usr/local/bin/wasm-opt
RUN rustup target add wasm32-unknown-unknown \
 && cargo install wasm-bindgen-cli --version "${WASM_BINDGEN_VERSION}" --locked
WORKDIR /src
COPY . .
RUN scripts/build-web.sh /out/dist \
 && cargo build -p server --release \
 && cp target/release/server /out/server

FROM gcr.io/distroless/cc-debian12
COPY --from=build /out/server /server
COPY --from=build /out/dist /dist
ENV STATIC_DIR=/dist PORT=8080
EXPOSE 8080
ENTRYPOINT ["/server"]
