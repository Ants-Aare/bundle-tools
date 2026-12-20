# Third-party code in the plugin

`src/plugin.wasm` contains code from these crates .
`zstd-sys` includes the C sources of Zstandard (GPL-2.0) and `libsqlite3-sys` the C sources of SQLite, which is in the public domain.

| Crate | Version | License |
| --- | --- | --- |
| [adler2](https://github.com/oyvindln/adler2) | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| [base64](https://github.com/marshallpierce/rust-base64) | 0.23.1 | MIT OR Apache-2.0 |
| [bitflags](https://github.com/bitflags/bitflags) | 2.13.2 | MIT OR Apache-2.0 |
| [block-buffer](https://github.com/RustCrypto/utils) | 0.12.3 | MIT OR Apache-2.0 |
| [bumpalo](https://github.com/fitzgen/bumpalo) | 3.20.4 | MIT OR Apache-2.0 |
| [bzip2](https://github.com/trifectatechfoundation/bzip2-rs) | 0.6.1 | MIT OR Apache-2.0 |
| [cfg-if](https://github.com/rust-lang/cfg-if) | 1.0.5 | MIT OR Apache-2.0 |
| [ciborium](https://github.com/enarx/ciborium) | 0.2.2 | Apache-2.0 |
| [ciborium-io](https://github.com/enarx/ciborium) | 0.2.2 | Apache-2.0 |
| [ciborium-ll](https://github.com/enarx/ciborium) | 0.2.2 | Apache-2.0 |
| [const-oid](https://github.com/RustCrypto/formats) | 0.10.3 | Apache-2.0 OR MIT |
| [constant_time_eq](https://codeberg.org/cesarb/constant_time_eq) | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| [crc32fast](https://github.com/srijs/rust-crc32fast) | 1.5.6 | MIT OR Apache-2.0 |
| [crypto-common](https://github.com/RustCrypto/traits) | 0.2.2 | MIT OR Apache-2.0 |
| [csv](https://github.com/BurntSushi/rust-csv) | 1.4.0 | Unlicense/MIT |
| [csv-core](https://github.com/BurntSushi/rust-csv) | 0.1.13 | Unlicense/MIT |
| [digest](https://github.com/RustCrypto/traits) | 0.11.3 | MIT OR Apache-2.0 |
| [equivalent](https://github.com/indexmap-rs/equivalent) | 1.0.3 | Apache-2.0 OR MIT |
| [fallible-iterator](https://github.com/sfackler/rust-fallible-iterator) | 0.3.0 | MIT/Apache-2.0 |
| [fallible-streaming-iterator](https://github.com/sfackler/fallible-streaming-iterator) | 0.1.9 | MIT/Apache-2.0 |
| [filetime](https://github.com/alexcrichton/filetime) | 0.2.30 | MIT/Apache-2.0 |
| [flate2](https://github.com/rust-lang/flate2-rs) | 1.1.11 | MIT OR Apache-2.0 |
| [getrandom](https://github.com/rust-random/getrandom) | 0.4.4 | MIT OR Apache-2.0 |
| [half](https://github.com/VoidStarKat/half-rs) | 2.7.1 | MIT OR Apache-2.0 |
| [hashbrown](https://github.com/rust-lang/hashbrown) | 0.17.2 | MIT OR Apache-2.0 |
| [hybrid-array](https://github.com/RustCrypto/hybrid-array) | 0.4.16 | MIT OR Apache-2.0 |
| [indexmap](https://github.com/indexmap-rs/indexmap) | 2.15.0 | Apache-2.0 OR MIT |
| [itoa](https://github.com/dtolnay/itoa) | 1.0.19 | MIT OR Apache-2.0 |
| [libbz2-rs-sys](https://github.com/trifectatechfoundation/libbzip2-rs) | 0.2.8 | bzip2-1.0.6 |
| [libsqlite3-sys](https://github.com/rusqlite/rusqlite) | 0.41.0 | MIT |
| [log](https://github.com/rust-lang/log) | 0.4.35 | MIT OR Apache-2.0 |
| [lzma-rust2](https://github.com/hasenbanck/lzma-rust2/) | 0.26.1 | Apache-2.0 |
| [md-5](https://github.com/RustCrypto/hashes) | 0.11.0 | MIT OR Apache-2.0 |
| [memchr](https://github.com/BurntSushi/memchr) | 2.8.4 | Unlicense OR MIT |
| [miniz_oxide](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | 0.9.1 | MIT OR Zlib OR Apache-2.0 |
| [proc-macro2](https://github.com/dtolnay/proc-macro2) | 1.0.107 | MIT OR Apache-2.0 |
| [quick-xml](https://github.com/tafia/quick-xml) | 0.42.0 | MIT |
| [quote](https://github.com/dtolnay/quote) | 1.0.47 | MIT OR Apache-2.0 |
| [rusqlite](https://github.com/rusqlite/rusqlite) | 0.44.0 | MIT |
| [rust_xlsxwriter](https://github.com/jmcnamara/rust_xlsxwriter) | 0.106.0 | MIT OR Apache-2.0 |
| [ryu](https://github.com/dtolnay/ryu) | 1.0.23 | Apache-2.0 OR BSL-1.0 |
| [serde](https://github.com/serde-rs/serde) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_bytes](https://github.com/serde-rs/bytes) | 0.11.19 | MIT OR Apache-2.0 |
| [serde_core](https://github.com/serde-rs/serde) | 1.0.230 | MIT OR Apache-2.0 |
| [serde_derive](https://github.com/serde-rs/serde) | 1.0.230 | MIT OR Apache-2.0 |
| [sha1](https://github.com/RustCrypto/hashes) | 0.11.0 | MIT OR Apache-2.0 |
| [sha2](https://github.com/RustCrypto/hashes) | 0.11.3 | MIT OR Apache-2.0 |
| [simd-adler32](https://github.com/mcountryman/simd-adler32) | 0.3.10 | MIT |
| [smallvec](https://github.com/smallvec/smallvec) | 1.16.7 | MIT OR Apache-2.0 |
| [syn](https://github.com/dtolnay/syn) | 2.0.119 | MIT OR Apache-2.0 |
| [syn](https://github.com/dtolnay/syn) | 3.0.10 | MIT OR Apache-2.0 |
| [tar](https://github.com/composefs/tar-rs) | 0.4.47 | MIT OR Apache-2.0 |
| [typed-path](https://github.com/chipsenkbeil/typed-path) | 0.13.0 | MIT OR Apache-2.0 |
| [typenum](https://github.com/paholg/typenum) | 1.20.1 | MIT OR Apache-2.0 |
| [unicode-ident](https://github.com/dtolnay/unicode-ident) | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [venial](https://github.com/PoignardAzur/venial) | 0.5.0 | MIT |
| [wasm-minimal-protocol](https://github.com/astrale-sharp/wasm-minimal-protocol) | 0.1.0 | not declared, see repository |
| [zerocopy](https://github.com/google/zerocopy) | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| [zerocopy-derive](https://github.com/google/zerocopy) | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT |
| [zeroize](https://github.com/RustCrypto/utils) | 1.9.2 | Apache-2.0 OR MIT |
| [zeroize_derive](https://github.com/RustCrypto/utils) | 1.5.0 | Apache-2.0 OR MIT |
| [zip](https://github.com/zip-rs/zip2) | 9.10.0 | MIT |
| [zlib-rs](https://github.com/trifectatechfoundation/zlib-rs) | 0.6.10 | Zlib |
| [zopfli](https://github.com/zopfli-rs/zopfli) | 0.8.4 | Apache-2.0 |
| [zstd](https://github.com/gyscos/zstd-rs) | 0.14.5 | BSD-3-Clause |
| [zstd-safe](https://github.com/gyscos/zstd-rs) | 8.4.0 | BSD-3-Clause |
| [zstd-sys](https://github.com/gyscos/zstd-rs) | 2.2.0+zstd.1.6.0 | BSD-3-Clause AND BSD-2-Clause |
