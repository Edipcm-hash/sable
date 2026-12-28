class Sable < Formula
  desc "Post-quantum hybrid file encryption with built-in sender signatures"
  homepage "https://github.com/Edipcm-hash/sable"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.2.0/sable-v2.2.0-macos-native.zip"
      sha256 "58cc10f3004e3fad38a275439c6ca889eff926445b86679283987b842d829edb"
    end
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.2.0/sable-v2.2.0-macos-x86_64.zip"
      sha256 "12d486f65115558454da1dd406314197e1661994264d908c6663e1cb6c801e7c"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.2.0/sable-v2.2.0-linux-x86_64-gnu.zip"
      sha256 "ed79d6fdb32fb7a4758be78cd4ed652c544ef3e62789e7813777f01edde420eb"
    end
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.2.0/sable-v2.2.0-linux-aarch64-gnu.zip"
      sha256 "22f01e27f8754b35ce101540f1aedaa43704f01c7f8dc159300968efafb00f83"
    end
  end

  def install
    bin.install "sable"
  end

  test do
    assert_match "2.1.0", shell_output("#{bin}/sable --version")
  end
end
