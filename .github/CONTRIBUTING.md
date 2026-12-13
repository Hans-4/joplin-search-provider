Create tarball
```bash
git archive --prefix='joplin-search-provider-[current version e.g 1.2.1]/' \
  --output="$HOME/rpmbuild/SOURCES/[current version e.g. v1.2.1].tar.gz" HEAD
```


### Build packages


Build RPM
```bash
podman run --rm -v "$PWD:/src:Z" almalinux:10 bash -euc '
  dnf install -y rpm-build rpmdevtools git dnf-plugins-core
  rpmdev-setuptree
  cd /src
  pkg=$(grep -m1 "^Name:" joplin-search-provider.spec | tr -s " " | cut -d " " -f2)
  ver=$(grep -m1 "^Version:" joplin-search-provider.spec | tr -s " " | cut -d " " -f2)
  git archive --prefix="${pkg}-${ver}/" --output=/root/rpmbuild/SOURCES/v${ver}.tar.gz HEAD
  cp joplin-search-provider.spec /root/rpmbuild/SPECS/
  dnf builddep -y /root/rpmbuild/SPECS/joplin-search-provider.spec
  rpmbuild -ba /root/rpmbuild/SPECS/joplin-search-provider.spec
  mkdir -p packaging-artifacts
  cp /root/rpmbuild/RPMS/*/*.rpm /root/rpmbuild/SRPMS/*.rpm packaging-artifacts/
'
```

Build DEB
```bash
podman run --rm -v "$PWD:/src:Z" -w /src rust:1-slim bash -c '
  ln -sf /usr/local/rustup/toolchains/*/bin/cargo /usr/local/bin/cargo
  ln -sf /usr/local/rustup/toolchains/*/bin/rustc /usr/local/bin/rustc
  apt-get update && apt-get install -y devscripts pkg-config libglib2.0-dev libsqlite3-dev
  dpkg-buildpackage -us -uc -b
'
```