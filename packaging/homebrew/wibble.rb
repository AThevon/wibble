# The Homebrew cask for Wibble, as a template: scripts/release.sh writes
# dist/wibble.rb from it with __VERSION__ and __SHA256__ filled in (the
# DMG's sha256). That file goes to Casks/wibble.rb in the tap
# AThevon/homebrew-tap; docs/releasing.md has the steps.
#
# The image is downloaded from wibble.pet, which serves the disk images
# (/dl/<file>, from its R2 bucket) and the app's update feed (SUFeedURL in
# packaging/Info.plist): move them together if they are ever hosted
# elsewhere.
cask "wibble" do
  version "__VERSION__"
  sha256 "__SHA256__"

  url "https://wibble.pet/dl/Wibble-#{version}.dmg"
  name "Wibble"
  desc "Small 3D creature that lives on your desktop"
  homepage "https://wibble.pet"

  livecheck do
    url "https://wibble.pet/appcast.xml"
    strategy :sparkle, &:short_version
  end

  # Sparkle updates the app in place; Homebrew leaves it to it.
  auto_updates true
  depends_on arch: :arm64
  depends_on macos: :sonoma

  app "Wibble.app"

  # It has no Dock icon to quit it from: Homebrew asks it to.
  uninstall quit: "pet.wibble.app"

  zap trash: [
    "~/Library/Application Support/Wibble",
    "~/Library/Caches/pet.wibble.app",
    "~/Library/HTTPStorages/pet.wibble.app",
    "~/Library/HTTPStorages/pet.wibble.app.binarycookies",
    "~/Library/Logs/Wibble",
    "~/Library/Preferences/pet.wibble.app.plist",
    "~/Library/Saved Application State/pet.wibble.app.savedState",
    "~/.local/share/wibble",
  ]
end
