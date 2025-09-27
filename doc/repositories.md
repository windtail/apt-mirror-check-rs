
```text
dists/
  bookworm/              # 发行版代号 (如 stable=bookworm, testing=trixie, unstable=sid)
    main/
      binary-amd64/
        Packages
        Packages.gz
        Packages.xz
        Release
      binary-arm64/
        Packages
        ...
      source/
        Sources
        Sources.gz
        Sources.xz
        Release
    contrib/
    non-free/
    Release
    InRelease
    Release.gpg
pool/
  main/
    a/
      apt/
        apt_2.5.5.dsc
        apt_2.5.5.tar.xz
        apt_2.5.5_amd64.deb
        apt-doc_2.5.5_all.deb
  contrib/
  non-free/
```

```text
flatrepo/
├── foo_1.0_amd64.deb
├── bar_2.3_amd64.deb
├── baz_1.5_all.deb
├── Packages
├── Packages.gz         ← 压缩版本（可选）
├── Sources            ← 若有源码包
├── Sources.gz
├── Release
├── InRelease
└── Release.gpg
```