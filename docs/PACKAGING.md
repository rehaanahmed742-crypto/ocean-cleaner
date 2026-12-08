# Packaging Guide

This document describes how to build Ocean Cleaner packages for various Linux distributions.

## Overview

| Format | Target | Tool | Output |
|--------|--------|------|--------|
| `.deb` | Debian/Ubuntu | `cargo-deb` | `ocean-cleaner_0.1.0_amd64.deb` |
| `.rpm` | Fedora/RHEL | `cargo-rpm` | `ocean-cleaner-0.1.0-1.x86_64.rpm` |
| `.AppImage` | Universal Linux | `appimagetool` | `ocean-x86_64.AppImage` |
| `.tar.gz` | Generic | `tar` | `ocean-x86_64-unknown-linux-gnu.tar.gz` |
| `PKGBUILD` | Arch Linux | `makepkg` | `ocean-cleaner-0.1.0-1-x86_64.pkg.tar.zst` |

## Prerequisites

### Debian/Ubuntu
```bash
sudo apt-get install cargo-deb dpkg-dev
# Or: cargo install cargo-deb
```

### Fedora/RHEL
```bash
sudo dnf install cargo-rpm rpm-build
# Or: cargo install cargo-rpm
```

### AppImage
```bash
# Download appimagetool
wget https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-x86_64.AppImage
chmod +x appimagetool-x86_64.AppImage
```

### Arch Linux
```bash
# Base-devel required for makepkg
sudo pacman -S base-devel
```

## Building Packages

### 1. Debian Package (.deb)

```bash
# Using cargo-deb (recommended)
cargo install cargo-deb
cargo deb --no-build --output-dir packaging/deb/

# Manual build
cargo build --release
mkdir -p packaging/deb/debian
# Copy control file to packaging/deb/debian/control
# Edit version in control
dpkg-deb --build packaging/deb ocean-cleaner_0.1.0_amd64.deb
```

**Control File** (`packaging/deb/control`):
```
Package: ocean-cleaner
Version: 0.1.0
Section: utils
Priority: optional
Architecture: amd64
Maintainer: Rehaan Ahmed <rehaanahmed.742@gmail.com>
Description: Ocean Cleaner - Thorough Linux application uninstaller and system cleaner
...
```

### 2. RPM Package (.rpm)

```bash
# Using cargo-rpm (recommended)
cargo install cargo-rpm
cargo rpm build --output-dir packaging/rpm/

# Manual build
cargo build --release
mkdir -p rpmbuild/{BUILD,RPMS,SOURCES,SPECS,SRPMS}
cp packaging/rpm/ocean-cleaner.spec rpmbuild/SPECS/
# Create source tarball
git archive --format=tar.gz --prefix=ocean-cleaner-0.1.0/ -o rpmbuild/SOURCES/ocean-cleaner-0.1.0.tar.gz HEAD
rpmbuild -ba rpmbuild/SPECS/ocean-cleaner.spec
```

**Spec File** (`packaging/rpm/ocean-cleaner.spec`):
```spec
Name:           ocean-cleaner
Version:        0.1.0
Release:        1%{?dist}
Summary:        Ocean Cleaner - Thorough Linux application uninstaller and system cleaner
License:        MIT
URL:            https://github.com/rehaanahmed/ocean-cleaner
Source0:        %{name}-%{version}.tar.gz
BuildRequires:  cargo >= 1.70
Requires:       trash-cli

%description
...
```

### 3. AppImage

```bash
# Build release binary
cargo build --release --target x86_64-unknown-linux-gnu

# Create AppDir structure
mkdir -p ocean.AppDir/usr/bin
cp target/x86_64-unknown-linux-gnu/release/ocean ocean.AppDir/usr/bin/

# Create desktop entry
cat > ocean.AppDir/ocean.desktop << 'EOF'
[Desktop Entry]
Name=Ocean Cleaner
Exec=ocean
Icon=ocean
Type=Application
Categories=System;Utility;
Terminal=true
EOF

# Create AppRun
cat > ocean.AppDir/AppRun << 'EOF'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
export PATH="${HERE}/usr/bin:${PATH}"
exec "${HERE}/usr/bin/ocean" "$@"
EOF
chmod +x ocean.AppDir/AppRun

# Create icon (optional)
# convert -size 256x256 xc:transparent -fill "#00BFFF" -draw "circle 128,128 128,20" ocean.AppDir/ocean.png

# Build AppImage
./appimagetool-x86_64.AppImage ocean.AppDir ocean-x86_64.AppImage
```

### 4. Arch Linux Package (PKGBUILD)

```bash
# Copy PKGBUILD to build directory
mkdir -p pkgbuild
cp packaging/arch/PKGBUILD pkgbuild/
cd pkgbuild

# Update sha256sums in PKGBUILD with actual checksum
# sha256sum ocean-cleaner-0.1.0.tar.gz

# Build package
makepkg -s

# Install locally
sudo pacman -U ocean-cleaner-0.1.0-1-x86_64.pkg.tar.zst
```

**PKGBUILD** (`packaging/arch/PKGBUILD`):
```bash
# Maintainer: Rehaan Ahmed <rehaanahmed.742@gmail.com>
pkgname=ocean-cleaner
pkgver=0.1.0
pkgrel=1
pkgdesc="Ocean Cleaner - Thorough Linux application uninstaller and system cleaner"
arch=('x86_64' 'aarch64')
url="https://github.com/rehaanahmed/ocean-cleaner"
license=('MIT')
depends=('gcc-libs' 'openssl' 'trash-cli')
makedepends=('cargo' 'rust')
source=("$pkgname-$pkgver.tar.gz::$url/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('SKIP')

build() {
  cd "$pkgname-$pkgver"
  cargo build --release --locked
}

package() {
  cd "$pkgname-$pkgver"
  install -Dm755 "target/release/ocean" "$pkgdir/usr/bin/ocean"
  install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
  install -Dm644 README.md "$pkgdir/usr/share/doc/$pkgname/README.md"
}
```

### 5. Generic Tarball

```bash
# Build for target
cargo build --release --target x86_64-unknown-linux-gnu

# Create tarball
mkdir -p release
cp target/x86_64-unknown-linux-gnu/release/ocean release/
cd release
tar czf ocean-x86_64-unknown-linux-gnu.tar.gz ocean
sha256sum ocean-x86_64-unknown-linux-gnu.tar.gz > ocean-x86_64-unknown-linux-gnu.tar.gz.sha256
```

## Cross-Compilation

### ARM64 (aarch64)

```bash
# Install cross
cargo install cross --git https://github.com/cross-rs/cross

# Build
cross build --release --target aarch64-unknown-linux-gnu

# Package
cross build --release --target aarch64-unknown-linux-gnu
mkdir -p release
cp target/aarch64-unknown-linux-gnu/release/ocean release/ocean-aarch64
tar czf ocean-aarch64-unknown-linux-gnu.tar.gz -C release ocean-aarch64
```

### Static Binary (musl)

```bash
# Add target
rustup target add x86_64-unknown-linux-musl

# Build
cargo build --release --target x86_64-unknown-linux-musl

# Package
mkdir -p release
cp target/x86_64-unknown-linux-musl/release/ocean release/ocean-musl
tar czf ocean-x86_64-unknown-linux-musl.tar.gz -C release ocean-musl
```

## CI/CD Integration

The `.github/workflows/build.yml` automates all packaging:

1. **Matrix build** for x86_64, aarch64, musl
2. **Native + cross compilation** via `cross`
3. **Package generation** for deb, rpm, AppImage
4. **Checksums** (SHA256) for all artifacts
5. **Auto-release** on tag push

### Triggering a Release

```bash
# Create and push tag
git tag v0.1.0
git push origin v0.1.0

# GitHub Actions will:
# 1. Build all targets
# 2. Create packages
# 3. Generate SHA256SUMS
# 4. Create GitHub Release with artifacts
```

## Testing Packages

### Debian Package
```bash
# Install in container
docker run --rm -it ubuntu:22.04 bash
apt-get update && apt-get install -y ./ocean-cleaner_0.1.0_amd64.deb
ocean --version
```

### RPM Package
```bash
# Install in container
docker run --rm -it fedora:39 bash
dnf install -y ./ocean-cleaner-0.1.0-1.x86_64.rpm
ocean --version
```

### AppImage
```bash
# Test on any distro
chmod +x ocean-x86_64.AppImage
./ocean-x86_64.AppImage --version
```

### Arch Package
```bash
# Build in clean chroot
extra-x86_64-build
# Or test locally
makepkg -s && sudo pacman -U *.pkg.tar.zst
```

## Versioning

Update version in:
1. `Cargo.toml` — `version = "0.1.0"`
2. `packaging/deb/control` — `Version: 0.1.0`
3. `packaging/rpm/ocean-cleaner.spec` — `Version: 0.1.0`
4. `packaging/arch/PKGBUILD` — `pkgver=0.1.0`

Use semantic versioning: `MAJOR.MINOR.PATCH`

## Signing Packages

### Debian
```bash
# Generate GPG key
gpg --gen-key

# Sign package
dpkg-sig -k <KEY_ID> --sign builder ocean-cleaner_0.1.0_amd64.deb
```

### RPM
```bash
# Configure RPM macros
cat > ~/.rpmmacros << 'EOF'
%_signature gpg
%_gpg_path ~/.gnupg
%_gpg_name <KEY_ID>
%__gpg_sign_cmd %{__gpg} gpg --batch --no-verbose --no-armor --passphrase-file %{__gpg_passphrase_file} --output %{__signature_filename} --detach-sig %{__plaintext_filename}
EOF

# Sign
rpmsign --addsign ocean-cleaner-0.1.0-1.x86_64.rpm
```

## Publishing

### AUR (Arch User Repository)
```bash
# Clone AUR package
git clone ssh://aur@aur.archlinux.org/ocean-cleaner.git
cd ocean-cleaner

# Update PKGBUILD and .SRCINFO
makepkg --printsrcinfo > .SRCINFO

# Commit and push
git add PKGBUILD .SRCINFO
git commit -m "Update to 0.1.0"
git push
```

### Homebrew (macOS/Linux)
```bash
# Create formula in homebrew-core or custom tap
# Formula/ocean-cleaner.rb
class OceanCleaner < Formula
  desc "Thorough Linux application uninstaller and system cleaner"
  homepage "https://github.com/rehaanahmed/ocean-cleaner"
  url "https://github.com/rehaanahmed/ocean-cleaner/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "<SHA256>"
  license "MIT"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  test do
    system "#{bin}/ocean", "--version"
  end
end
```

### Snap Store
```bash
# Create snapcraft.yaml
name: ocean-cleaner
version: '0.1.0'
summary: Thorough Linux application uninstaller and system cleaner
description: |
  Ocean Cleaner completely removes applications from Linux systems.
grade: stable
confinement: classic

parts:
  ocean-cleaner:
    plugin: rust
    source: .
```

### Flatpak
```bash
# Create org.ocean.OceanCleaner.yaml
app-id: org.ocean.OceanCleaner
runtime: org.freedesktop.Platform
runtime-version: '23.08'
sdk: org.freedesktop.Sdk
command: ocean
finish-args:
  - --filesystem=home
  - --filesystem=host
modules:
  - name: ocean-cleaner
    buildsystem: cargo
    build-options:
      env:
        CARGO_HOME: /run/build/ocean-cleaner/cargo
    sources:
      - type: archive
        url: https://github.com/rehaanahmed/ocean-cleaner/archive/refs/tags/v0.1.0.tar.gz
        sha256: <SHA256>
```

## Checklist for Release

- [ ] Update version in all files
- [ ] Update CHANGELOG.md
- [ ] Run full test suite: `cargo test`
- [ ] Build all targets locally
- [ ] Test each package format
- [ ] Generate SHA256SUMS
- [ ] Create and push git tag
- [ ] Verify GitHub Actions release
- [ ] Update AUR/Homebrew/Snap/Flatpak
- [ ] Announce release