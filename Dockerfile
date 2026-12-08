FROM rust:1.85-slim-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends gcc-mingw-w64-x86-64 gcc-mingw-w64-i686 && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-pc-windows-gnu i686-pc-windows-gnu
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY build.rs ./
COPY assets ./assets
COPY src ./src
ENV CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc CARGO_TARGET_I686_PC_WINDOWS_GNU_LINKER=i686-w64-mingw32-gcc
ARG APP_GIT_SHA=unknown
ARG APP_GIT_STATE=Unknown
ARG APP_BUILD_ORIGIN=Unknown
ARG APP_BUILD_DATE
ARG APP_RUN_NUMBER
ARG APP_RUN_ATTEMPT
ARG APP_RUN_ID
ARG APP_WORKFLOW
RUN export APP_BUILD_DATE="${APP_BUILD_DATE:-$(date -u +%Y-%m-%dT%H:%M:%SZ)}" && cargo test --locked --lib && cargo build --locked --release --target x86_64-pc-windows-gnu && cargo build --locked --release --target i686-pc-windows-gnu
RUN mkdir /out && cp target/x86_64-pc-windows-gnu/release/editor-xml.exe /out/EditorXML-x64.exe && cp target/i686-pc-windows-gnu/release/editor-xml.exe /out/EditorXML-x86.exe
COPY collect-notices.sh ./
RUN bash ./collect-notices.sh
FROM scratch AS export
COPY --from=build /out/ /
