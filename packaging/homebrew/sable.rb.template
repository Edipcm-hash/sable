class Sable < Formula
  desc "Post-quantum hybrid file encryption with built-in sender signatures"
  homepage "https://github.com/Edipcm-hash/sable"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.4.0/sable-v2.4.0-macos-native.zip"
      sha256 "5b08339c192bdb3272285bd55bdfc2c0ea811372193a076b7002306dc14bd900"
    end
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.4.0/sable-v2.4.0-macos-x86_64.zip"
      sha256 "5292da34c65dc55929cd506dfdae4bc36293242302a836df3bac18c3e28c464e"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.4.0/sable-v2.4.0-linux-x86_64-gnu.zip"
      sha256 "64d4309274ff7c620ed530ef4da86ddf0d6c94246ccb957e5763a68b54ab9faf"
    end
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.4.0/sable-v2.4.0-linux-aarch64-gnu.zip"
      sha256 "1124daeca49cd6daf0fd01f8c26dabb696b529b8221224d023e996117e5c3cc4"
    end
  end

  def install
    bin.install "sable"
  end

  test do
    assert_match "2.4.0", shell_output("#{bin}/sable --version")
  end
end
