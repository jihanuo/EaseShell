use super::*;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{
    NSBitmapImageFileType, NSBitmapImageRep, NSPasteboard, NSPasteboardItem, NSPasteboardWriting,
};
use objc2_foundation::{NSArray, NSDictionary, NSString};
const FILE: &str = "public.file-url";
const TEXT: &str = "public.utf8-plain-text";
const PNG: &str = "public.png";
const TIFF: &str = "public.tiff";
pub(super) fn available() -> bool {
    true
}
pub(super) fn stamp() -> u64 {
    NSPasteboard::generalPasteboard().changeCount() as u64
}
pub(super) fn formats() -> R<Formats> {
    let board = NSPasteboard::generalPasteboard();
    let mut f = Formats {
        stamp: stamp(),
        ..Default::default()
    };
    if let Some(types) = board.types() {
        for t in types.iter() {
            match t.to_string().as_str() {
                REMOTE_FORMAT => f.remote = true,
                FILE | "com.apple.pasteboard.promised-file-url" | "NSFilenamesPboardType" => {
                    f.files = true
                }
                PNG | TIFF => f.image = true,
                TEXT => f.text = true,
                _ => (),
            }
        }
    }
    Ok(f)
}
pub(super) fn read(_: isize, f: Formats) -> R<Native> {
    let board = NSPasteboard::generalPasteboard();
    let mut data = Native::default();
    let kind = NSString::from_str;
    if f.remote {
        data.reference = board
            .stringForType(&kind(REMOTE_FORMAT))
            .map(|s| s.to_string());
    } else if f.files {
        let items = board.pasteboardItems().ok_or(INVALID)?;
        if !(1..=4096).contains(&items.count()) {
            return Err(INVALID.into());
        }
        for item in items.iter() {
            let s = item.stringForType(&kind(FILE)).ok_or(INVALID)?;
            data.paths.push(file_url(&s.to_string())?);
        }
    } else {
        if f.text {
            let t = board
                .stringForType(&kind(TEXT))
                .filter(|s| s.length() <= MAX_TEXT)
                .ok_or(INVALID)?;
            data.text = Some(t.to_string());
        }
        if f.image {
            let bytes = if let Some(png) = board.dataForType(&kind(PNG)) {
                png
            } else {
                let tiff = board
                    .dataForType(&kind(TIFF))
                    .filter(|b| b.length() <= picture::RAW_LIMIT)
                    .ok_or(INVALID)?;
                let image = NSBitmapImageRep::imageRepWithData(&tiff).ok_or(INVALID)?;
                picture::dimensions(
                    u32::try_from(image.pixelsWide()).map_err(|_| INVALID)?,
                    u32::try_from(image.pixelsHigh()).map_err(|_| INVALID)?,
                )?;
                // No encoder properties. The empty dictionary has the declared key and value types.
                unsafe {
                    image.representationUsingType_properties(
                        NSBitmapImageFileType::PNG,
                        &NSDictionary::new(),
                    )
                }
                .ok_or(INVALID)?
            };
            if bytes.length() > IMAGE_LIMIT {
                return Err(INVALID.into());
            }
            data.png = Some(bytes.to_vec());
        }
    }
    Ok(data)
}
pub(super) fn write(_: isize, data: Export, expected: Option<u64>) -> R<()> {
    let entries = match data {
        Export::Remote(t) => vec![(REMOTE_FORMAT, t)],
        Export::Files(paths) => paths
            .into_iter()
            .map(|p| {
                url::Url::from_file_path(p)
                    .map(|u| (FILE, u.to_string()))
                    .map_err(|_| INVALID)
            })
            .collect::<Result<Vec<_>, _>>()?,
    };
    let mut items = Vec::new();
    for (ty, value) in entries {
        let item = NSPasteboardItem::new();
        if !item.setString_forType(&NSString::from_str(&value), &NSString::from_str(ty)) {
            return Err(INVALID.into());
        }
        items.push(ProtocolObject::<dyn NSPasteboardWriting>::from_retained(
            item,
        ));
    }
    let board = NSPasteboard::generalPasteboard();
    if expected.is_some_and(|s| s != stamp()) {
        return Err(CHANGED.into());
    }
    board.clearContents();
    if !board.writeObjects(&NSArray::from_retained_slice(&items)) {
        return Err("复制文件失败".into());
    }
    Ok(())
}
#[cfg(test)]
pub(super) fn test_owner() -> isize {
    0
}
