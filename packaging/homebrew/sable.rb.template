class Sable < Formula
  desc "Post-quantum hybrid file encryption with built-in sender signatures"
  homepage "https://github.com/Edipcm-hash/sable"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.1.0/sable-v2.1.0-macos-native.zip"
      sha256 "562fc22d2c0d34c15fd8aa807244fd767283d9856a03eedc703333708f5de585"
    end
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.1.0/sable-v2.1.0-macos-x86_64.zip"
      sha256 "dd008a0371a0b158416caeb111787d5d932b291bb89feab6f07b593853da06fd"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.1.0/sable-v2.1.0-linux-x86_64-gnu.zip"
      sha256 "f9467268f5a803b5c3398f89e5bb4a7e05fa476071ae2a3b108cdeb52f1d7183"
    end
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.1.0/sable-v2.1.0-linux-aarch64-gnu.zip"
      sha256 "c372c8c3777e57f565536cd043359f12432ed73c703769ef1543c3c0c341bd3d"
    end
  end

  def install
    bin.install "sable"
  end

  test do
    assert_match "2.1.0", shell_output("#{bin}/sable --version")
  end
end
