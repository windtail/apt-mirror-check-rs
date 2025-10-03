# Intro

apt-mirror is a tool to create a debian/ubuntu mirror locally. 
It's a good tool, but sometimes we get corrupted packages. 
apt-mirror-check is aimed at revealing this kind of error early.

This is a complete rewrite rust version of [apt-mirror-check](https://github.com/windtail/apt-mirror-check.git).

# Install

```shell
cargo install apt-mirror-check
```

or download from [release page](https://github.com/windtail/apt-mirror-check-rs/releases), 
the binary files are compiled against musl libc statically.

# Usage

After installation, **apt-mirror-check** and **apt-mirror-check-repo** console command is available, check

```shell
apt-mirror-check --help
apt-mirror-check-repo --help
```

`apt-mirror-check` is the compatible version of original python version [apt-mirror-check](https://github.com/windtail/apt-mirror-check.git),
it **DOES NOT** support flat repository. 

It is a little bit hard to guess repository root if considering flat repo. 
For simplicity, `apt-mirror-check-repo` is introduced, we should specify the repository root directory manually.

Welcome to create issue if you have any question or want to report a bug. 
Please run `apt-mirror-check/apt-mirror-check-repo -vvvvv` to get more verbose output before reporting.

# How it works

- `Release` file in repository root contains all meta files of a repository, especially `Packages` or its variants `Packages.gz`, `Packages.xz`.
- Each `Packages` file contains a list of packages, all packages' hash can be found in some `Packages` file or its variants.

So the workflow is as following:

1. Parse `Release` file in repository root, get all meta files' hash and check them
2. Parse all `Packages` or its variants, get all packages' hash and check them

> All checking are done in parallel through rayon!
