# Joplin Search Provider

By default, Joplin doesn't integrate into the GNOME Shell search. This simple package, written in Rust, fixes that.

<img width="1043" height="317" alt="demo image" src="https://github.com/user-attachments/assets/a64d6f3e-93e0-4748-81ef-177290a6eae2" />

## Installation


### RPM Package (Fedora)

#### 1. COPR (recommended)

1. Enable the COPR repository:
   ```
   sudo dnf copr enable hans-4/joplin-search-provider
   ```
2. Install the package:
   ```
   sudo dnf install joplin-search-provider
   ```
3. You may have to set a [custom db path](#set-db-path)

#### 2. Local Install
1. Download the latest RPM file from [GitHub](https://github.com/Hans-4/joplin-search-provider/releases)
2. Install package with `dnf localinstall`
   ```
   sudo dnf localinstall /path/to/package.rpm
   ```

### DEB Package (Debian)
*DEB packages are currently installed manually. A better solution will follow soon.*

1. Download the latest DEB file from [GitHub](https://github.com/Hans-4/joplin-search-provider/releases)
2. Install the package with `apt`
   ```
   sudo apt install /path/to/package.deb
   ```


### Manual Installation
1. Build the project:
    ```
    cargo build --release
    ```
2. Install the binary:
    ```
    sudo cp target/release/joplin-search-provider /usr/bin/
    ```
3. Install the D-Bus service file:
    ```
    sudo cp data/io.github.hans4.JoplinSearchProvider.service /usr/share/dbus-1/services/
    ```
4. Install the search provider configuration:
    ```
    sudo cp data/io.github.hans4.JoplinSearchProvider.search-provider.ini /usr/share/gnome-shell/search-providers/
    ```
5. You may have to set a [custom db path](#set-db-path)

### Set db path
By default, the search provider looks for the Joplin database at:
```
/home/YOUR_USERNAME/.config/joplin-desktop/database.sqlite
```
If your database is in a different location, set the `JOPLIN_DB_PATH` environment variable:
```
export JOPLIN_DB_PATH="/path/to/your/joplin/database.sqlite"
```
To make it permanent, add it to your `~/.bashrc`
