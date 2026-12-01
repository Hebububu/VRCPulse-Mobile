"""Install the VRCPulse app icon into a Dioxus-generated iOS .app on macOS."""

import argparse
import plistlib
import shutil
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

CATALOG = Path(__file__).resolve().parent.parent / "images" / "ios" / "Assets.xcassets"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("app", type=Path, help="path to the built .app bundle")
    parser.add_argument(
        "--device-identity",
        help="signing identity for an already signed device build; omit for a simulator build",
    )
    args = parser.parse_args()
    app = args.app.resolve()
    info_path = app / "Info.plist"
    if app.suffix != ".app" or not info_path.is_file():
        parser.error(f"no iOS .app bundle at {app}")

    info = plistlib.loads(info_path.read_bytes())
    platform = "iphoneos" if args.device_identity else "iphonesimulator"
    if args.device_identity:
        subprocess.run(["codesign", "--display", app], check=True)

    with TemporaryDirectory() as temp:
        staging = Path(temp)
        partial_plist = staging / "AppIcon.plist"
        output = staging / "compiled"
        output.mkdir()
        subprocess.run(
            [
                "xcrun", "--sdk", platform, "actool", CATALOG,
                "--compile", output,
                "--platform", platform,
                "--minimum-deployment-target", info.get("MinimumOSVersion", "15.0"),
                "--target-device", "iphone",
                "--target-device", "ipad",
                "--app-icon", "AppIcon",
                "--output-partial-info-plist", partial_plist,
            ],
            check=True,
        )
        icon_info = plistlib.loads(partial_plist.read_bytes())
        if "CFBundleIcons" not in icon_info:
            raise RuntimeError("actool did not emit a primary app icon")
        info.update(icon_info)
        for resource in output.iterdir():
            shutil.copyfile(resource, app / resource.name)
        info_path.write_bytes(plistlib.dumps(info))

    sign = ["codesign", "--force", "--sign", args.device_identity or "-"]
    if args.device_identity:
        sign.append("--preserve-metadata=entitlements,flags")
    subprocess.run([*sign, app], check=True)


if __name__ == "__main__":
    main()
