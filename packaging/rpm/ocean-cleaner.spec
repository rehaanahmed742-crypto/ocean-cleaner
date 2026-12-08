Name:           ocean-cleaner
Version:        0.1.0
Release:        1%{?dist}
Summary:        Ocean Cleaner - Thorough Linux application uninstaller and system cleaner

License:        MIT
URL:            https://github.com/rehaanahmed/ocean-cleaner
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  cargo >= 1.70
BuildRequires:  rust >= 1.70
Requires:       trash-cli

%description
Ocean Cleaner is a powerful tool for completely removing applications from Linux
systems. It uninstalls packages and cleans up all associated configuration files,
caches, data directories, and orphaned files.

Features:
* Supports apt/dpkg, Flatpak, Snap, AppImage, Cargo, Go, pipx, npm packages
* Finds and removes orphaned configs, caches, empty directories, broken symlinks
* Interactive TUI for safe, visual cleaning
* Dry-run mode for safety
* Trash/backup before deletion

%prep
%autosetup -n %{name}-%{version}

%build
cargo build --release

%install
mkdir -p %{buildroot}%{_bindir}
install -m 755 target/release/ocean %{buildroot}%{_bindir}/ocean

%files
%license LICENSE
%doc README.md
%{_bindir}/ocean

%changelog
* %(date +"%a %b %d %Y") Rehaan Ahmed <rehaanahmed.742@gmail.com> - 0.1.0-1
- Initial release