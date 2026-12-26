<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>NWS: U.S. Weather Warnings</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The current watches, warnings and advisories for
weather in the United States with their areas, from the National Weather Service. [More](docs/nws.md).

```sql
SELECT * FROM nws_warnings(ARRAY[-125.0, 24.0, -66.0, 50.0]) LIMIT 10
```

```sh
bazel build //:nws   # bazel-bin/nws.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
