# Template for a Homebrew tap. Fill in the SHA-256 values from dist/SHA256SUMS of
# a published release; it does not work until that release exists.
class Masu < Formula
  desc "Portable, reproducible document compiler for humans and AI agents"
  homepage "https://github.com/sotamisaki/masu"
  version "0.1.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/sotamisaki/masu/releases/download/v0.1.0/masu-0.1.0-aarch64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_SHA256"
    end
    on_intel do
      url "https://github.com/sotamisaki/masu/releases/download/v0.1.0/masu-0.1.0-x86_64-apple-darwin.tar.gz"
      sha256 "REPLACE_WITH_SHA256"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/sotamisaki/masu/releases/download/v0.1.0/masu-0.1.0-aarch64-unknown-linux-musl.tar.gz"
      sha256 "REPLACE_WITH_SHA256"
    end
    on_intel do
      url "https://github.com/sotamisaki/masu/releases/download/v0.1.0/masu-0.1.0-x86_64-unknown-linux-musl.tar.gz"
      sha256 "REPLACE_WITH_SHA256"
    end
  end

  def install
    bin.install "masu"
    prefix.install "LICENSE", "THIRD_PARTY_LICENSES"
  end

  test do
    assert_match "self-test: ok", shell_output("#{bin}/masu doctor")
  end
end
