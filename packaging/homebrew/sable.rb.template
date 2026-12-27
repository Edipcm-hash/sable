class Sable < Formula
  desc "Post-quantum hybrid file encryption with built-in sender signatures"
  homepage "https://github.com/Edipcm-hash/sable"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.1.1/sable-v2.1.1-macos-native.zip"
      sha256 "d3976f22e33efc098beff4733a6f489184ae6b3e63ad2677ac72bea356cd700b"
    end
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.1.1/sable-v2.1.1-macos-x86_64.zip"
      sha256 "dfe89e1314bcc1d4cd5463d0555cd43001ac9d3be18c013b4b30c5c7cae02b3a"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.1.1/sable-v2.1.1-linux-x86_64-gnu.zip"
      sha256 "7fe8c9c95cba8220640be502d7c3e980cce7b6c61e81922f1ac56055471ffba4"
    end
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.1.1/sable-v2.1.1-linux-aarch64-gnu.zip"
      sha256 "6af8424fbf13d88ef32075ec2346e8b721dad677b68a4fc81ab12c7b25fa8a50"
    end
  end

  def install
    bin.install "sable"
  end

  test do
    assert_match "2.1.0", shell_output("#{bin}/sable --version")
  end
end
