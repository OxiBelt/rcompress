# The reference tools of each format: GNU gzip, pigz (zlib), Zstandard, XZ
# Utils, bzip2, Brotli and LZ4, from the Alpine release the base image pins.
# The tools are the `reference` suite's in tests/e2e/e2e.py; the harness
# runs them as user 65532 without a network.
FROM alpine:3.25@sha256:69447917796609cfd4bc55d0e4989e311549510ca3c5ee4eb768e25dce5f78bc
RUN apk add --no-cache gzip pigz zstd xz bzip2 brotli lz4
USER 65532:65532
