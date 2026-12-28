class Sable < Formula
  desc "Post-quantum hybrid file encryption with built-in sender signatures"
  homepage "https://github.com/Edipcm-hash/sable"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.5.0/sable-v2.5.0-macos-native.zip"
      sha256 "7b38eacbf4eb21f8804e565d747d79b15dfab0e51e5a23640063f9a975a5308a"
    end
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.5.0/sable-v2.5.0-macos-x86_64.zip"
      sha256 "db703cd6e658051b17c01214f7b1f3deeafdae00c9fc213cf2aa4c44206937af"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.5.0/sable-v2.5.0-linux-x86_64-gnu.zip"
      sha256 "af675e10693a5d59d14b5fb3978a8e1fa016b74496c7f182032ba354b0e73b2a"
    end
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.5.0/sable-v2.5.0-linux-aarch64-gnu.zip"
      sha256 "f5f14f98d8120bfde075dc1decc84f2c4111be7d37e4b9d24aa13ce951d22b1a"
    end
  end

  def install
    bin.install "sable"
  end

  test do
    assert_match "2.5.0", shell_output("#{bin}/sable --version")
  end
end
