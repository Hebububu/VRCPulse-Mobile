"""Puts the VRCPulse logo into the Gradle project that `dx build` generates.

dx 0.7.10 rewrites app/src/main/res with its default launcher icons on every build and
has no setting for a custom one (dioxus-cli src/build/android.rs), so this runs after
dx and before Gradle. Usage:  python scripts/android_icon.py [gradle-app-dir]
"""

import shutil
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
LOGO = REPO / "images" / "VRCPulse.png"
FLAT_ICON = REPO / "images" / "ios" / "Assets.xcassets" / "AppIcon.appiconset" / "AppIcon.png"
DEFAULT_APP = REPO / "target" / "dx" / "vrcpulse" / "debug" / "android" / "app"
DENSITIES = ["mdpi", "hdpi", "xhdpi", "xxhdpi", "xxxhdpi"]

# A 29% inset on each side leaves 45.36 dp of the 108 dp layer. The source logo
# has a 488/512-width alpha bounding box, so it fills 60% of the 72 dp viewport.
ADAPTIVE = """<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@drawable/ic_launcher_background" />
    <foreground android:drawable="@drawable/ic_launcher_foreground" />
</adaptive-icon>
"""
BACKGROUND = """<?xml version="1.0" encoding="utf-8"?>
<shape xmlns:android="http://schemas.android.com/apk/res/android" android:shape="rectangle">
    <solid android:color="#FFFFFF" />
</shape>
"""
FOREGROUND = """<?xml version="1.0" encoding="utf-8"?>
<inset xmlns:android="http://schemas.android.com/apk/res/android"
    android:drawable="@mipmap/ic_launcher_logo"
    android:inset="29%" />
"""


def main() -> int:
    app = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_APP
    res = app / "app" / "src" / "main" / "res"
    if not res.is_dir():
        print(f"no Gradle res dir at {res}; run dx build first", file=sys.stderr)
        return 1
    for image in (LOGO, FLAT_ICON):
        if not image.is_file():
            print(f"icon artwork missing: {image}", file=sys.stderr)
            return 1

    for density in DENSITIES:
        folder = res / f"mipmap-{density}"
        folder.mkdir(exist_ok=True)
        # Same resource name with two extensions is a Gradle error: drop dx's webp.
        for old in folder.glob("ic_launcher.*"):
            old.unlink()
        shutil.copyfile(FLAT_ICON, folder / "ic_launcher.png")
        shutil.copyfile(LOGO, folder / "ic_launcher_logo.png")

    (res / "mipmap-anydpi-v26").mkdir(exist_ok=True)
    (res / "mipmap-anydpi-v26" / "ic_launcher.xml").write_text(ADAPTIVE, encoding="utf-8")
    (res / "drawable").mkdir(exist_ok=True)
    (res / "drawable" / "ic_launcher_background.xml").write_text(BACKGROUND, encoding="utf-8")
    # dx writes the foreground under drawable-v24; replace it there and drop any copy
    # in drawable so only one definition exists.
    (res / "drawable-v24").mkdir(exist_ok=True)
    (res / "drawable-v24" / "ic_launcher_foreground.xml").write_text(FOREGROUND, encoding="utf-8")
    stale = res / "drawable" / "ic_launcher_foreground.xml"
    if stale.exists():
        stale.unlink()
    print(f"launcher icon set from {LOGO.relative_to(REPO)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
