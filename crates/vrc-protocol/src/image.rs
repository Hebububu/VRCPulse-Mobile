//! VRChat image URL shapes (eng review D8). All of VRChat's URL rules live here; the
//! app only renders the result.
//!
//! VRChat stores pictures as files (`.../file/file_<id>/<version>[/file]`) and serves
//! resized copies at `.../image/file_<id>/<version>/<pixels>`. Both forms load
//! directly in an `<img>` without the session cookie; asking for the `image` form at
//! the size we draw keeps rows light.

use crate::API_BASE;

/// How a picture URL is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageShape {
    /// `.../image/file_<id>/<version>/<pixels>`: a resized copy.
    Sized,
    /// `.../file/file_<id>/<version>` or `.../file/file_<id>/<version>/file`: the upload.
    File,
    /// Anything else (legacy CDN URLs, other hosts).
    Other,
}

/// The file id and version in a VRChat file or image URL, plus its shape.
fn parse(url: &str) -> Option<(ImageShape, &str, &str)> {
    let trimmed = url.trim();
    let path = trimmed.split(['?', '#']).next().unwrap_or(trimmed).trim_end_matches('/');
    let segments: Vec<&str> = path.split('/').collect();
    let at = segments.windows(2).position(|w| matches!(w[0], "file" | "image") && w[1].starts_with("file_"))?;
    let (kind, id) = (segments[at], segments[at + 1]);
    let version = *segments.get(at + 2)?;
    if !is_file_id(id) || !is_digits(version) {
        return None;
    }
    let rest = &segments[at + 3..];
    let shape = match (kind, rest) {
        ("file", []) | ("file", ["file"]) => ImageShape::File,
        ("image", [px]) if is_digits(px) => ImageShape::Sized,
        _ => return None,
    };
    Some((shape, id, version))
}

fn is_file_id(id: &str) -> bool {
    id.len() > "file_".len() && id["file_".len()..].chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

fn is_digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

pub fn classify(url: &str) -> ImageShape {
    parse(url).map(|(shape, _, _)| shape).unwrap_or(ImageShape::Other)
}

/// The picture as VRChat's resized `image` URL at `px` pixels, for both the `file` and
/// `image` shapes. Any other URL is returned unchanged.
pub fn thumb_size(url: &str, px: u32) -> String {
    match parse(url) {
        Some((_, id, version)) => format!("{API_BASE}image/{id}/{version}/{px}"),
        None => url.to_string(),
    }
}

/// Short name for logs (shape only, never the URL).
pub fn shape_name(shape: ImageShape) -> &'static str {
    match shape {
        ImageShape::Sized => "image",
        ImageShape::File => "file",
        ImageShape::Other => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZED: &str = "https://api.vrchat.cloud/api/1/image/file_0a0a-1b/7/256";
    const FILE: &str = "https://api.vrchat.cloud/api/1/file/file_0a0a-1b/3/file";
    const FILE_SHORT: &str = "https://api.vrchat.cloud/api/1/file/file_0a0a-1b/3";
    const CDN: &str = "https://d348imysud55la.cloudfront.net/thumbnails/123.thumbnail-500.png";

    #[test]
    fn classifies_each_shape() {
        assert_eq!(classify(SIZED), ImageShape::Sized);
        assert_eq!(classify(&format!("{SIZED}?etag=1")), ImageShape::Sized);
        assert_eq!(classify(FILE), ImageShape::File);
        assert_eq!(classify(FILE_SHORT), ImageShape::File);
        assert_eq!(classify(&format!("{FILE}/")), ImageShape::File);
        assert_eq!(classify(CDN), ImageShape::Other);
        assert_eq!(classify(""), ImageShape::Other);
        assert_eq!(classify("https://api.vrchat.cloud/api/1/image/notafile/7/256"), ImageShape::Other);
        assert_eq!(classify("https://api.vrchat.cloud/api/1/image/file_ab/7/big"), ImageShape::Other);
        assert_eq!(classify("https://api.vrchat.cloud/api/1/file/file_zz/7/file"), ImageShape::Other, "not a hex id");
        assert_eq!(classify("https://api.vrchat.cloud/api/1/file/file_ab/x/file"), ImageShape::Other);
    }

    #[test]
    fn rewrites_file_and_image_urls_to_the_sized_image() {
        let want = "https://api.vrchat.cloud/api/1/image/file_0a0a-1b/7/128";
        assert_eq!(thumb_size(SIZED, 128), want);
        assert_eq!(thumb_size(&format!("{SIZED}?etag=1"), 128), want);
        assert_eq!(thumb_size(FILE, 128), "https://api.vrchat.cloud/api/1/image/file_0a0a-1b/3/128");
        assert_eq!(thumb_size(FILE_SHORT, 256), "https://api.vrchat.cloud/api/1/image/file_0a0a-1b/3/256");
        assert_eq!(thumb_size(CDN, 128), CDN);
    }
}
