# Changelog

## Unreleased

- Bump MSRV from 1.83.0 to 1.88.0 for `encoding_rs`. [#99](https://github.com/rust-syndication/atom/pull/99)
- Replace C0 control characters, which XML 1.0 forbids, with U+FFFD when writing a feed or entry instead of producing a document that conforming parsers reject. [`#101`](https://github.com/rust-syndication/atom/pull/101)
- **Breaking:** replace `chrono` with `jiff`. `FixedDateTime` is now an alias of `jiff::ZonedDateTime`, and the crate re-exports `jiff`. Parsing one with `FromStr` needs a bracketed zone, such as `2017-06-03T15:15:44-05:00[-05:00]`. With `with-serde`, UTC dates serialize as `+00:00` instead of `Z`. Dates after 9999-12-30T22:00Z, the end of jiff's range, now fail to parse, and unknown zone names such as `CET` are read as UTC.

## 0.12.10 - 2026-07-30

- Add standalone entry I/O: `Entry::read_from`, `Entry::write_to`, `Entry::write_with_config`, and `FromStr`/`ToString` impls, mirroring the existing `Feed` API. Standalone serialization declares the Atom namespace on the `<entry>` root; entries embedded in a `<feed>` do not.
- Add `Entry::namespaces`, mirroring `Feed::namespaces`: `xmlns:*` bindings on the `<entry>` element are captured on parse and re-emitted on write, so extension prefixes resolve to namespace URIs and standalone documents with prefixed extension markup stay namespace-valid across a round trip.

## 0.12.9 - 2026-07-03

- Update `quick-xml` to `0.41` and migrate to the normalized quick-xml attribute API. [`#95`](https://github.com/rust-syndication/atom/pull/95)

## 0.12.8 - 2026-05-10

- Enables the parsing of elements defined in another namespace in Person constructs [`#91`](https://github.com/rust-syndication/atom/pull/91)
- Update `quick-xml` to `0.38` [`#92`](https://github.com/rust-syndication/atom/pull/92)
- Bump MSRV (Minimum Supported Rust Version) from 1.57.0 to 1.83.0
- Replace `Never` type from the `never` crate with `Infallible` from std [`#93`](https://github.com/rust-syndication/atom/pull/93)
- Update `quick-xml` to `0.39` [`#94`](https://github.com/rust-syndication/atom/pull/94)

## 0.12.7 - 2025-02-16

- Publish tests [`#90`](https://github.com/rust-syndication/atom/pull/90)

## 0.12.6 - 2024-12-20

- Fix a regression: make `Error` and `XmlError` be `Send` and `Sync` again [`#89`](https://github.com/rust-syndication/atom/pull/89)

## 0.12.5 - 2024-11-16

- Remove ambiguous statements about escaping from documentation. [`#85`](https://github.com/rust-syndication/atom/pull/85)
- Update `quick-xml` to `0.37`. [`#86`](https://github.com/rust-syndication/atom/pull/86)
- Clarify usage of `src` attribute of a `Content` structure. [`#87`](https://github.com/rust-syndication/atom/pull/87)

## 0.12.4 - 2024-08-28

- Update `quick-xml` to `0.32`. [`#82`](https://github.com/rust-syndication/atom/pull/82)
- Update `quick-xml` to `0.36`. [`#83`](https://github.com/rust-syndication/atom/pull/83)

## 0.12.3 - 2024-05-11

- Bump MSRV (Minimum Supported Rust Version) from 1.56.0 to 1.57.0 [`#80`](https://github.com/rust-syndication/atom/pull/80)
- Update `quick-xml` and `derive_builder` dependencies. [`#81`](https://github.com/rust-syndication/atom/pull/81)

## 0.12.2 - 2023-07-26

- Upgrade `quick_xml` to `0.30` [`#78`](https://github.com/rust-syndication/atom/pull/78)

## 0.12.1 - 2023-03-27

- Upgrade `quick_xml` to `0.28` [`#77`](https://github.com/rust-syndication/atom/pull/77)

## 0.12.0 - 2022-12-29

- Wrap `quick_xml::XmlError` into a newtype [`#65`](https://github.com/rust-syndication/atom/pull/65)
- Implement `std::error::Error` for `XmlError`. Mark helper traits as `pub(crate)` to prevent their accidental leakage to public API [`#66`](https://github.com/rust-syndication/atom/pull/66)
- Bump MSRV (Minimum Supported Rust Version) from 1.40.0 to 1.56.0 [`#66`](https://github.com/rust-syndication/atom/pull/66) and [`#69`](https://github.com/rust-syndication/atom/pull/69) and [`#74`](https://github.com/rust-syndication/atom/pull/74)
- Upgrade `quick_xml` to `0.27` and `derive_builder` to `0.12` [`#67`](https://github.com/rust-syndication/atom/pull/67)
- Allow to configure emitted XML [`#70`](https://github.com/rust-syndication/atom/pull/70)
- Switch to Rust 2021 Edition [`#74`](https://github.com/rust-syndication/atom/pull/74)
- Remove unused error case `Error::Utf8` [`#73`](https://github.com/rust-syndication/atom/pull/73)

## 0.11.0 - 2021-10-20

- Disable clock feature of chrono to mitigate RUSTSEC-2020-0159 [`#57`](https://github.com/rust-syndication/atom/pull/57)
- Escape Content's value unless it contains xhtml [`#52`](https://github.com/rust-syndication/atom/pull/52)
- Preserve entities and open tags (e.g `&amp;`, `<br/>`) in xhtml content [`#53`](https://github.com/rust-syndication/atom/pull/53)
- Add support of xml:base and xml:land in a Feed [`#55`](https://github.com/rust-syndication/atom/pull/55)

## 0.10.0 - 2021-06-06

- Infallible builders [`13af228`](https://github.com/rust-syndication/atom/commit/13af228967934f6869886a42bd6427cd6d24da64)
- Introduce Text type to represent Atom Text constructs [`45cbd6b`](https://github.com/rust-syndication/atom/commit/45cbd6b61af57a4bcfc98600b5510139c75baf10)
- Rename text::ContentType to TextType [`fa32372`](https://github.com/rust-syndication/atom/commit/fa323721845b496b9264ab92937fa3f29ca11c1d)

## 0.9.1 - 2021-01-07

- update quick-xml version to 0.20 [`48caa33`](https://github.com/rust-syndication/atom/commit/48caa33be11f33ad543de29b2522c90766a5eaf9)

## 0.9.0 - 2020-05-13

- Update quick-xml to 0.18 [`#28`](https://github.com/rust-syndication/atom/pull/28)
- Diligently parse dates [`#23`](https://github.com/rust-syndication/atom/pull/23)
- Expose all fields of the model types [`#25`](https://github.com/rust-syndication/atom/pull/25)

## 0.8.0 - 2020-01-23

- Add a default builders feature that can be disabled [`#19`](https://github.com/rust-syndication/atom/pull/19)
- Handwrite Error conformance so thiserror is not needed [`#18`](https://github.com/rust-syndication/atom/pull/18)
- Use thiserror instead of failure [`#17`](https://github.com/rust-syndication/atom/pull/17)
- prepare for 0.8.0 release [`ce4c783`](https://github.com/rust-syndication/atom/commit/ce4c783d01edf8266456a49bf2c2a75da10d5b24)

## 0.7.0 - 2019-12-15

- update dependencies [`#16`](https://github.com/rust-syndication/atom/pull/16)
- add feature: with-serde [`#13`](https://github.com/rust-syndication/atom/pull/13)
- replace String with ::chrono::DateTime&lt;::chrono::FixedOffset&gt; [`#12`](https://github.com/rust-syndication/atom/pull/12)
- update edition: from 2015 to 2018 [`b74bb6a`](https://github.com/rust-syndication/atom/commit/b74bb6ac8243187008cb084c661592e7aa887426)

## 0.6.0 - 2018-05-29

- prevent mixed content warning on crates.io [`#8`](https://github.com/rust-syndication/atom/pull/8)
- update quick-xml and use failure crate for Error [`7d75966`](https://github.com/rust-syndication/atom/commit/7d759667cfae0f90b7449e09dbe08678aed47c0b)

## 0.5.8 - 2018-02-12

- Optionally implement Serialize/Deserialize for data structures (fixes #5) [`#5`](https://github.com/rust-syndication/atom/issues/5)

## 0.5.7 - 2018-01-27

- fix text extraction [`78d62f0`](https://github.com/rust-syndication/atom/commit/78d62f0527ee9a339b9016362fdd2e02688ef74d)

## 0.5.6 - 2017-11-27

- Update quick-xml to 0.10 [`9cf8d23`](https://github.com/rust-syndication/atom/commit/9cf8d23c55efd08a6bb5369ea64370f02b60cfeb)

## 0.5.5 - 2017-11-07

- content type needs to be xhtml for xhtml content [`#2`](https://github.com/rust-syndication/atom/pull/2)

## 0.5.4 - 2017-07-16

- Derive builders with Into&lt;T&gt; and default values [`e72b20a`](https://github.com/rust-syndication/atom/commit/e72b20aa259292b8c9e390252266a1b7057d42e0)

## 0.5.3 - 2017-07-02

- Write Atom namespace [`#1`](https://github.com/rust-syndication/atom/issues/1)
- Formatted with rustfmt-nightly 0.1.7 [`5a5812c`](https://github.com/rust-syndication/atom/commit/5a5812c9a504fef681a3bfe11c069e43655767c9)

## 0.5.2 - 2017-06-23

- Added examples for Extension methods [`b5acfe0`](https://github.com/rust-syndication/atom/commit/b5acfe0a21f556d0205279bb7160151b2a7e5823)
- Added builders using derive_builders, added missing extension setter methods [`33ddd21`](https://github.com/rust-syndication/atom/commit/33ddd21e55739b7c9a7c01203c028bc64d197878)

## 0.5.1 - 2017-06-23

- Fixed Cargo.toml category slug [ci skip] [`3711804`](https://github.com/rust-syndication/atom/commit/3711804ade9769b29ca698296337a334003bbb8f)

## 0.5.0 - 2017-06-23

- Added reading, tests [`9cb8e2b`](https://github.com/rust-syndication/atom/commit/9cb8e2be94a67aee2e9a69624ba8e7473ab83ad9)
- Added writing [`338c840`](https://github.com/rust-syndication/atom/commit/338c840ee780c8c9726a63171684a094e1d7ccf0)
- Added support for extensions [`825d782`](https://github.com/rust-syndication/atom/commit/825d7821a47dcddada177e1d37fe20a35786bd63)
