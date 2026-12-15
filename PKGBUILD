pkgname=radioglobe-bin
pkgver=0.1.2
pkgrel=1
pkgdesc="Interactive world map explorer and live radio streaming player for your terminal (prebuilt binary)"
arch=('x86_64')
url="https://github.com/GaneshMystic/RadioGlobe"
license=('MIT')
depends=('mpv')
provides=('radioglobe')
conflicts=('radioglobe')
source=("https://github.com/GaneshMystic/RadioGlobe/releases/download/v${pkgver}/radioglobe-x86_64-unknown-linux-gnu.tar.gz")
sha256sums=('SKIP')

package() {
    install -Dm755 "radioglobe" "$pkgdir/usr/bin/radioglobe"
}





