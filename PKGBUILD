_pkgname=rustfuck
pkgname="${_pkgname}"
pkgver=0.1.2
pkgrel=1
pkgdesc="brainfuck interpreter written in rust"
arch=("x86_64")
pkgver() {
    git describe --tags --abbrev=0
}

build() {

    cargo build --release

}
package() {
    echo "$PWD"
    cd ".."
    install -Dm0755 -t $pkgdir/usr/bin target/release/${_pkgname}
}