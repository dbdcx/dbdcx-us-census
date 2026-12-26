<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>U.S. Census Tracts</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The census tracts and block groups of the United
States with their outlines, from TIGERweb of the U.S. Census Bureau. [More](docs/us-census.md).

```sql
SELECT * FROM census_tracts(ARRAY[-90.35, 32.20, -90.05, 32.45]) LIMIT 10
```

```sh
bazel build //:us-census   # bazel-bin/us-census.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
