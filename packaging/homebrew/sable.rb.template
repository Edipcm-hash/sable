class Sable < Formula
  desc "Post-quantum hybrid file encryption with built-in sender signatures"
  homepage "https://github.com/Edipcm-hash/sable"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.6.0/sable-v2.6.0-macos-native.zip"
      sha256 "59852576306e08eeabb0d785a58c41aafbc6445fc75aaf93584e6ae157498b2e"
    end
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.6.0/sable-v2.6.0-macos-x86_64.zip"
      sha256 "a4ff605bb493fa83dfda96de93b813c9301b299e3f021bb9bcc13a2d70c4ae97"
    end
  end

  on_linux do
    on_intel do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.6.0/sable-v2.6.0-linux-x86_64-gnu.zip"
      sha256 "547db049aff202aff3ac95fb1eeac3896667e030c333c139bfb1bcbb0e3c9301"
    end
    on_arm do
      url "https://github.com/Edipcm-hash/sable/releases/download/v2.6.0/sable-v2.6.0-linux-aarch64-gnu.zip"
      sha256 "76505f27d28b379e25e9061306e1401d19a6ac0b7d028db3f3d18904e4835d1a"
    end
  end

  def install
    bin.install "sable"
  end

  test do
    assert_match "2.6.0", shell_output("#{bin}/sable --version")
  end
end
