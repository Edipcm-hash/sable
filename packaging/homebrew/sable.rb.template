class Sable < Formula
  desc "Post-quantum hybrid file encryption with built-in sender signatures"
  homepage "https://github.com/Edipcm-hash/sable"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.3.0/sable-v2.3.0-macos-native.zip"
      sha256 "a9658beb8f872a2e3de561295a848852477b3d11eeb1ac80af8751a06284fa9a"
    end
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.3.0/sable-v2.3.0-macos-x86_64.zip"
      sha256 "17b39588a50792b5a298afc2e4145d60be32bd2481ec3212e47621dd8b71d4fd"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.3.0/sable-v2.3.0-linux-x86_64-gnu.zip"
      sha256 "3563af35c22397daef363d411408845ae8b01386ad494cca85c8156a73bd8e9f"
    end
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.3.0/sable-v2.3.0-linux-aarch64-gnu.zip"
      sha256 "1ae320cf0aa77a3303f77739db80f9e580bb09af7c3628e3ccef7be3b3a91110"
    end
  end

  def install
    bin.install "sable"
  end

  test do
    assert_match "2.3.0", shell_output("#{bin}/sable --version")
  end
end
