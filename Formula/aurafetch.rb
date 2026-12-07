class Aurafetch < Formula
  desc "Customizable macOS system information CLI"
  homepage "https://github.com/mutasim77/aurafetch"
  url "https://github.com/mutasim77/aurafetch/releases/download/v0.2.0/aurafetch-v0.2.0-source.tar.gz"
  sha256 "0f2c4881a135f439c5c37704309531e159d920e4b759ef9ec422e63dc1b32667"
  license "MIT"

  depends_on :macos

  resource "aurafetch-binary" do
    on_arm do
      url "https://github.com/mutasim77/aurafetch/releases/download/v0.2.0/aurafetch-v0.2.0-aarch64-apple-darwin.zip"
      sha256 "f5255b78bd70399224270127626ed915dd0259408aaea969d69f471587dd071e"
    end

    on_intel do
      url "https://github.com/mutasim77/aurafetch/releases/download/v0.2.0/aurafetch-v0.2.0-x86_64-apple-darwin.zip"
      sha256 "c589f007e4d781167ee3b4249e465ea12c4eed5ee2218e0dbd3b8be83ba1fd47"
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
