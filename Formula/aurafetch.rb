class Aurafetch < Formula
  desc "Customizable macOS system information CLI"
  homepage "https://github.com/mutasim77/aurafetch"
  url "https://github.com/mutasim77/aurafetch/releases/download/v0.3.0/aurafetch-v0.3.0-source.tar.gz"
  sha256 "349df6793705fef1a071ac7c4cd35121606e4e4f8848f41d965995b187356fb4"
  license "MIT"

  depends_on :macos

  resource "aurafetch-binary" do
    on_arm do
      url "https://github.com/mutasim77/aurafetch/releases/download/v0.3.0/aurafetch-v0.3.0-aarch64-apple-darwin.zip"
      sha256 "95f7ebab5946ce44d2f9bd53c2038ec413ce55e004339bdc780b9fd4ec293759"
    end

    on_intel do
      url "https://github.com/mutasim77/aurafetch/releases/download/v0.3.0/aurafetch-v0.3.0-x86_64-apple-darwin.zip"
      sha256 "8309c58f4d1155a5e7dfadb1c96f46cbddb85277eb652ef7233c6487782e8fc1"
    end
  end

  def install
    resource("aurafetch-binary").stage do
      bin.install Dir["aurafetch", "aurafetch-*/aurafetch"].fetch(0)
    end
    generate_completions_from_executable(bin/"aurafetch", "--completions")
  end

  test do
    assert_match "macOS", shell_output("#{bin}/aurafetch --preview --minimal")
    assert_match "orbit", shell_output("#{bin}/aurafetch --list-art")
    assert_match "mu", shell_output("#{bin}/aurafetch --list-art")
    assert_match "syrup", shell_output("#{bin}/aurafetch --preview --art pancakes")
  end
end
