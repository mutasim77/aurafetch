class Aurafetch < Formula
  desc "Customizable macOS system information CLI"
  homepage "https://github.com/mutasim77/aurafetch"
  url "https://github.com/mutasim77/aurafetch/releases/download/v0.4.0/aurafetch-v0.4.0-source.tar.gz"
  sha256 "bc9b6ccd2d8339edccd26503e985a31ee48c8c35f2b59b4cdf02a8ce986b2669"
  license "MIT"

  depends_on :macos

  resource "aurafetch-binary" do
    on_arm do
      url "https://github.com/mutasim77/aurafetch/releases/download/v0.4.0/aurafetch-v0.4.0-aarch64-apple-darwin.zip"
      sha256 "9f9113789ede5178686a79649b33321016828fd7e8a4601f9961db328447db27"
    end

    on_intel do
      url "https://github.com/mutasim77/aurafetch/releases/download/v0.4.0/aurafetch-v0.4.0-x86_64-apple-darwin.zip"
      sha256 "bde722cddf10ff7ab2d49c7185be86ab9c5140ea2ad01870787a817fc7b3da1d"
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
    assert_match "mut", shell_output("#{bin}/aurafetch --list-art")
    assert_match "syrup", shell_output("#{bin}/aurafetch --preview --art pancakes")
  end
end
