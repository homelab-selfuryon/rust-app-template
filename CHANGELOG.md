# Changelog

## [0.2.4](https://github.com/homelab-selfuryon/rust-app-template/compare/v0.2.3...v0.2.4) (2026-12-07)


### Bug Fixes

* **deps:** require serde_json 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650) ([#51](https://github.com/homelab-selfuryon/rust-app-template/issues/51)) ([35eaa16](https://github.com/homelab-selfuryon/rust-app-template/commit/35eaa169243e4ac5db18ec03e42f317488d7f0ed))

## [0.2.3](https://github.com/homelab-selfuryon/rust-app-template/compare/v0.2.2...v0.2.3) (2026-12-03)


### Bug Fixes

* **ci:** github-workflows v1.2.1 ([#45](https://github.com/homelab-selfuryon/rust-app-template/issues/45)) ([6b0dc64](https://github.com/homelab-selfuryon/rust-app-template/commit/6b0dc6481f2c007ed7a5a61c65c2ce156cc9db15))

## [0.2.2](https://github.com/homelab-selfuryon/rust-app-template/compare/v0.2.1...v0.2.2) (2026-12-03)


### Bug Fixes

* **deps:** build on trixie, run on distroless cc-debian13 ([#43](https://github.com/homelab-selfuryon/rust-app-template/issues/43)) ([0ecd54d](https://github.com/homelab-selfuryon/rust-app-template/commit/0ecd54ded13c3f06f85afb131670d8b71fe1be5e))

## [0.2.1](https://github.com/homelab-selfuryon/rust-app-template/compare/v0.2.0...v0.2.1) (2026-12-03)


### Bug Fixes

* **ci:** allow re-running a release from its tag ([#40](https://github.com/homelab-selfuryon/rust-app-template/issues/40)) ([de4a32a](https://github.com/homelab-selfuryon/rust-app-template/commit/de4a32ad97e8dd727680ab439116ef00537434d3))
* **deps:** update dependency homelab-selfuryon/platform-kit to v0.3.0 ([#41](https://github.com/homelab-selfuryon/rust-app-template/issues/41)) ([a11d79d](https://github.com/homelab-selfuryon/rust-app-template/commit/a11d79d65971b8c2c64ce5d391d2cc9920e96276))

## [0.2.0](https://github.com/homelab-selfuryon/rust-app-template/compare/v0.1.1...v0.2.0) (2026-12-02)


### Features

* enable metrics and add the render-diff job ([#39](https://github.com/homelab-selfuryon/rust-app-template/issues/39)) ([fbe9fdb](https://github.com/homelab-selfuryon/rust-app-template/commit/fbe9fdbfdd03a2f400ef3e152309ce293810d0a4))
* serve Prometheus metrics on METRICS_PORT ([#36](https://github.com/homelab-selfuryon/rust-app-template/issues/36)) ([e0c1643](https://github.com/homelab-selfuryon/rust-app-template/commit/e0c164344830d0ee1706c1a16e133a2a24c2acec))

## [0.1.1](https://github.com/homelab-selfuryon/rust-app-template/compare/v0.1.0...v0.1.1) (2026-11-16)


### Bug Fixes

* **deps:** update rust crate jsonwebtoken to v12 ([#16](https://github.com/homelab-selfuryon/rust-app-template/issues/16)) ([27314d9](https://github.com/homelab-selfuryon/rust-app-template/commit/27314d984098202439721b229275e535fd03196e))

## 0.1.0 (2026-11-11)


### Features

* initial Rust app template ([f70b18f](https://github.com/homelab-selfuryon/rust-app-template/commit/f70b18f55a3b255e46067a0300b0e9c981864e2c))


### Bug Fixes

* **ci:** Register gets packages: read; app jobs skip the template itself ([#2](https://github.com/homelab-selfuryon/rust-app-template/issues/2)) ([ec91835](https://github.com/homelab-selfuryon/rust-app-template/commit/ec91835face14e3505d0dec80cb56e3cdc89eceb))
* listen on [::], platform-kit v0.1.3 ([#3](https://github.com/homelab-selfuryon/rust-app-template/issues/3)) ([cea5f26](https://github.com/homelab-selfuryon/rust-app-template/commit/cea5f262070ca49e6b21d0f10fbe966c27e4b124))
