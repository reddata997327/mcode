//! Per-component build recipes — the Rust translation of the `build` /
//! `install` / `configureOptions` methods of the component classes
//! (src/xampp-components.tcl, src/apache.tcl, src/mysql.tcl, src/php.tcl,
//! src/perl.tcl, src/cpan.tcl).
//!
//! A recipe is a sequence of steps; each step is a shell command line
//! (executed with `sh -c` by the driver after tarball extraction) plus the
//! working directory (relative to the src dir). Recipes are emitted verbatim
//! into the build plan; when a real build runs they are executed exactly in
//! this order.

use crate::component::{Component, Kind};

#[derive(Debug, Clone)]
pub struct RecipeStep {
    /// Description shown in the plan (e.g. `configure`, `make`, `install`).
    pub label: &'static str,
    /// Working directory relative to the component's srcdir (`""` = srcdir).
    pub workdir: &'static str,
    /// Shell command line.
    pub command: String,
}

#[derive(Debug, Clone)]
pub struct Recipe {
    pub steps: Vec<RecipeStep>,
}

fn prefix(output: &std::path::Path) -> String {
    output.display().to_string()
}

/// Build the recipe for a component on linux-x64.
pub fn recipe_for(component: &Component, output: &std::path::Path, srcdir: &str) -> Recipe {
    let p = prefix(output);
    let jobs = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(2);
    let mut steps = Vec::new();
    match component.class_name.as_str() {
        "apache" => {
            // parity: apache.tcl / xampp-components.tcl configureOptions
            let opts = format!(
                "--prefix={p} --enable-nonportable-atomics --enable-so --enable-cgid \
                 --sysconfdir={p}/etc --enable-auth-anon --enable-auth-dbm --enable-auth-digest \
                 --enable-file-cache --enable-echo --enable-charset-lite --enable-cache \
                 --enable-disk-cache --enable-mem-cache --enable-ext-filter --enable-case-filter \
                 --enable-case-filter-in --enable-deflate --enable-mime-magic --enable-cern-meta \
                 --enable-expires --enable-headers --enable-usertrack --enable-unique-id \
                 --enable-proxy --enable-proxy-connect --enable-proxy-ftp --enable-proxy-http \
                 --enable-bucketeer --enable-http --enable-info --enable-suexec --enable-cgid \
                 --enable-vhost-alias --enable-speling --enable-rewrite --enable-so --with-z={p} \
                 --with-expat={p} --enable-dav --enable-dav-fs --enable-mods-shared=most \
                 --with-mpm=prefork --with-suexec-caller=nobody --with-suexec-docroot={p}/htdocs \
                 --without-berkeley-db --enable-ldap --with-ldap --enable-auth-ldap \
                 --enable-authnz-ldap --enable-ipv6 --enable-dbd --enable-https --with-nghttp2={p} \
                 --with-mysql={p} --with-apr={p}/bin/apr-1-config \
                 --with-apr-util={p}/bin/apu-1-config --with-pcre={p} --enable-modules=all \
                 --enable-ssl --with-ssl={p} --with-brotli={p}"
            );
            steps.push(step("configure", "", format!("./configure {opts}")));
            steps.push(step("make", "", format!("make --jobs={jobs}")));
            steps.push(step("install", "", format!("make --jobs={jobs} install")));
        }
        "php" | "php74" | "php80" | "php81" | "php82" | "php83" | "php84" | "php85" | "php86" => {
            // parity: php class configureOptions (linux branch, php >= 7.4)
            let opts = format!(
                "--prefix={p} --with-apxs2={p}/bin/apxs --with-config-file-path={p}/etc \
                 --with-mysql=mysqlnd --enable-inline-optimization --disable-debug \
                 --enable-bcmath --enable-calendar --enable-ctype --enable-exif --enable-ftp \
                 --enable-magic-quotes --enable-shmop --disable-sigchild --enable-sysvsem \
                 --enable-sysvshm --enable-wddx --with-gdbm={p} --with-jpeg-dir={p} \
                 --with-png-dir={p} --with-freetype-dir={p} --with-zlib=yes --with-zlib-dir={p} \
                 --with-openssl={p} --with-xsl={p} --with-ldap={p} --with-gd --with-imap-ssl \
                 --with-gettext={p} --with-mssql=shared,{p} --with-pdo-dblib=shared,{p} \
                 --with-sybase-ct={p} --with-mysql-sock={p}/var/mysql/mysql.sock \
                 --with-mcrypt={p} --with-mhash={p} --enable-sockets --enable-mbstring=all \
                 --with-curl={p} --enable-mbregex --enable-zend-multibyte --enable-exif \
                 --with-bz2={p} --with-sqlite=shared,{p} --with-sqlite3={p} \
                 --with-libxml-dir={p} --enable-soap --with-xmlrpc --enable-pcntl \
                 --with-mysqli=mysqlnd --with-pgsql=shared,{p}/ \
                 --with-iconv={p} --with-pdo-mysql=mysqlnd --with-pdo-pgsql={p}/postgresql \
                 --with-pdo_sqlite={p} --with-icu-dir={p} --enable-fileinfo --enable-phar \
                 --enable-zip --enable-mbstring --disable-huge-code-pages --enable-intl \
                 --with-libzip --with-pear --enable-gd --with-jpeg --with-webp \
                 --with-freetype --with-zip={p}"
            );
            steps.push(step(
                "configure",
                "",
                format!("CFLAGS=\"-std=gnu99 $CFLAGS\" ./configure {opts}"),
            ));
            steps.push(step("make", "", format!("make --jobs={jobs}")));
            steps.push(step("install", "", format!("make --jobs={jobs} install")));
            // parity: install() copies versioned binaries
            let v = &component.version;
            steps.push(step(
                "versioned-binaries",
                "",
                format!(
                    "cd {p}/bin && for f in php php-cgi phpize php-config; do cp -f \"$f\" \"$f-{v}\" && ln -sf \"$f-{v}\" \"$f\"; done"
                ),
            ));
            steps.push(step(
                "php-ini",
                "",
                format!("cp -f php.ini-production {p}/etc/php.ini"),
            ));
        }
        "mariadb10" => {
            // parity: mariadb10 build() cmake invocation (linux branch)
            let opts = format!(
                "-DCMAKE_INSTALL_PREFIX={p} -DINSTALL_PLUGINDIR=lib/mysql/plugin \
                 -DENABLED_LOCAL_INFILE=ON -DMYSQL_UNIX_ADDR={p}/var/mysql/mysql.sock \
                 -DINSTALL_SBINDIR=sbin -DSYSCONFDIR={p}/etc -DDEFAULT_SYSCONFDIR={p}/etc \
                 -DMYSQL_DATADIR={p}/var/mysql -DINSTALL_INFODIR={p}/info -DWITH_SSL=system \
                 -DWITH_INNOBASE_STORAGE_ENGINE=1 -DWITH_ARCHIVE_STORAGE_ENGINE=1 \
                 -DWITH_BLACKHOLE_STORAGE_ENGINE=1 -DWITH_PERFSCHEMA_STORAGE_ENGINE=1 \
                 -DWITH_FEDERATED_STORAGE_ENGINE=1 -DWITH_PARTITION_STORAGE_ENGINE=1 \
                 -DOPENSSL_INCLUDE_DIR={p}/include -DOPENSSL_ROOT_DIR={p}/ \
                 -DINSTALL_SCRIPTDIR={p}/bin -DINSTALL_SUPPORTFILESDIR={p}/share/mysql \
                 -DCMAKE_PREFIX_PATH={p}/include/ncurses/ -DCURSES_INCLUDE_PATH={p}/include/ncurses/ \
                 -DPLUGIN_ROCKSDB=NO -DPLUGIN_TOKUDB=NO -DWITHOUT_MROONGA_STORAGE_ENGINE=YES \
                 -DPLUGIN_PROVIDER_LZ4=NO -DPLUGIN_PROVIDER_LZO=NO -DCLIENT_PLUGIN_ZSTD=OFF \
                 -DPLUGIN_PROVIDER_LZMA=NO -DINSTALL_MYSQLSHAREDIR=share/mysql"
            );
            steps.push(step("cmake", "", format!("CXX=g++ cmake . {opts}")));
            steps.push(step("make", "", format!("make --jobs={jobs}")));
            steps.push(step("install", "", format!("make --jobs={jobs} install")));
            steps.push(step(
                "cleanup",
                "",
                format!(
                    "cd {p} && rm -rf COPYING.LESSER CREDITS EXCEPTIONS-CLIENT scripts support-files include/mysql"
                ),
            ));
        }
        "perl" => {
            // parity: perl build() `sh Configure -Dprefix=... -des -Dcc=gcc -Dusethreads -Accflags='-fPIC'`
            steps.push(step(
                "configure",
                "",
                format!("sh Configure -Dprefix={p} -des -Dcc=gcc -Dusethreads -Accflags='-fPIC'"),
            ));
            steps.push(step("make", "", format!("make --jobs={jobs}")));
            steps.push(step("install", "", format!("make --jobs={jobs} install")));
        }
        "proftpd" => {
            let opts = format!(
                "--with-modules=mod_sql:mod_sql_mysql:mod_tls \
                 --with-includes={p}/include:{p}/include/ncurses --with-libraries={p}/lib/"
            );
            steps.push(step("configure", "", format!("./configure {opts}")));
            steps.push(step("make", "", format!("make --jobs={jobs}")));
            steps.push(step("install", "", format!("make --jobs={jobs} install")));
        }
        "phpmyadmin" => {
            // parity: phpmyadmin install(): plain copy + config substitution
            steps.push(step(
                "install",
                "",
                format!(
                    "rm -rf {p}/phpmyadmin && cp -R {srcdir} {p}/phpmyadmin && cd {p}/phpmyadmin && cp -f config.sample.inc.php config.inc.php"
                ),
            ));
            steps.push(step(
                "config",
                "",
                format!(
                    "sed -i -e \"s/$cfg\\['blowfish_secret'\\] = '';/\\$cfg['blowfish_secret'] = 'xampp';/\" \
                             -e \"s/$cfg\\['Servers'\\][$i\\]['auth_type'] = 'cookie';/\\$cfg['Servers'][$i]['auth_type'] = 'config';\\n$cfg['Servers'][$i]['user'] = 'root';\\n$cfg['Servers'][$i]['password'] = '';/\" \
                             -e \"s/$cfg\\['Servers'\\][$i\\]['AllowNoPassword'] = false;/\\$cfg['Servers'][$i]['AllowNoPassword'] = true;/\" \
                             {p}/phpmyadmin/config.inc.php"
                ),
            ));
        }
        "icu4c" => {
            // parity: runConfigureICU Linux --prefix=... --enable-rpath
            steps.push(step(
                "configure",
                "source",
                format!("./runConfigureICU Linux --prefix={p} --enable-rpath"),
            ));
            steps.push(step("make", "source", format!("make --jobs={jobs}")));
            steps.push(step(
                "install",
                "source",
                format!("make --jobs={jobs} install"),
            ));
        }
        "modperl" => {
            steps.push(step(
                "configure",
                "",
                format!("perl Makefile.PL MP_APXS={p}/bin/apxs MP_APR_CONFIG={p}/bin/apr-1-config"),
            ));
            steps.push(step("make", "", format!("make --jobs={jobs}")));
            steps.push(step("install", "", format!("make --jobs={jobs} install")));
        }
        name if name.starts_with("cpan") => {
            // parity: cpanLibrary build()/install()
            steps.push(step("configure", "", format!("{p}/bin/perl Makefile.PL")));
            steps.push(step("make", "", format!("make --jobs={jobs}")));
            steps.push(step("install", "", format!("make --jobs={jobs} install")));
        }
        "xamppUnixWorkspace" | "unixXamppMysqlData" | "xamppHtdocsUnix" => {
            // workspace-style components only ship files; extraction is the build
            steps.push(step("install", "", format!("cp -R {srcdir}/* {p}/")));
        }
        _ => {
            // Generic autotools recipe for the libraries shipped in the stack
            // (parity with the default library class build/install chain).
            if matches!(component.kind, Kind::Library | Kind::Program | Kind::Pecl)
                && !component.no_tarball
            {
                steps.push(step("configure", "", format!("./configure --prefix={p}")));
                steps.push(step("make", "", format!("make --jobs={jobs}")));
                steps.push(step("install", "", format!("make --jobs={jobs} install")));
            } else {
                steps.push(step("install", "", format!("cp -R {srcdir}/* {p}/")));
            }
        }
    }
    Recipe { steps }
}

fn step(label: &'static str, workdir: &'static str, command: String) -> RecipeStep {
    RecipeStep {
        label,
        workdir,
        command,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn php() -> Component {
        Component {
            class_name: "php83".into(),
            name: "php".into(),
            fullname: "PHP".into(),
            version: "8.3.37".into(),
            rev: String::new(),
            kind: Kind::Library,
            tarball_name: None,
            dir_name: None,
            unique_identifier: Some("XAMPP83".into()),
            license_relative_path: Some("LICENSE".into()),
            license_notes: None,
            patch_level: None,
            no_tarball: false,
        }
    }

    #[test]
    fn php_recipe_has_configure_make_install_and_ini() {
        let r = recipe_for(&php(), &PathBuf::from("/opt/lampp"), "/tmp/src/php-8.3.37");
        let labels: Vec<&str> = r.steps.iter().map(|s| s.label).collect();
        assert_eq!(
            labels,
            vec![
                "configure",
                "make",
                "install",
                "versioned-binaries",
                "php-ini"
            ]
        );
        assert!(r.steps[0]
            .command
            .contains("--with-apxs2=/opt/lampp/bin/apxs"));
        assert!(r.steps[4]
            .command
            .contains("php.ini-production /opt/lampp/etc/php.ini"));
    }

    #[test]
    fn apache_recipe_uses_rpath_style_prefix() {
        let apache = Component {
            class_name: "apache".into(),
            name: "apache".into(),
            fullname: "Apache".into(),
            version: "2.4.71".into(),
            rev: String::new(),
            kind: Kind::Library,
            tarball_name: Some("httpd-2.4.71".into()),
            dir_name: Some("apache".into()),
            unique_identifier: Some("apache".into()),
            license_relative_path: Some("LICENSE".into()),
            license_notes: None,
            patch_level: Some("1".into()),
            no_tarball: false,
        };
        let r = recipe_for(&apache, &PathBuf::from("/opt/lampp"), "");
        assert!(r.steps[0].command.contains("--with-mpm=prefork"));
        assert!(r.steps[0].command.contains("--prefix=/opt/lampp"));
    }
}
