# BusyBox's own implementations of gzip, bzip2 and xz decompression, an
# independent second opinion next to the reference tools. The tools are the
# `busybox` suite's in tests/e2e/e2e.py.
FROM busybox:1.38-musl@sha256:80e38f9a1b39188b8bdb28879178edb322a4402b081a9aedda1924609decd6f6
USER 65532:65532
