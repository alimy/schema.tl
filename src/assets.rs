use std::borrow::Cow;

use gpui_kit::*;

/// The application's asset source: the embedded images first, then the
/// bundled Lucide icons of gpui-kit-assets.
pub struct AppAssets;

static SEARCH_ICON: &[u8] = include_bytes!("../resources/img/ic_search_black_24px.svg");
static DOWNLOAD_ICON: &[u8] = include_bytes!("../resources/img/ic_cloud_download_white_24px.svg");
static PLANE_PNG: &[u8] = include_bytes!("../resources/img/telegram-plane.png");

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match path {
            "img/ic_search_black_24px.svg" => Ok(Some(Cow::Borrowed(SEARCH_ICON))),
            "img/ic_cloud_download_white_24px.svg" => Ok(Some(Cow::Borrowed(DOWNLOAD_ICON))),
            "img/telegram-plane.png" => Ok(Some(Cow::Borrowed(PLANE_PNG))),
            _ => gpui_kit::assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut entries = vec![
            SharedString::from("img/ic_search_black_24px.svg"),
            SharedString::from("img/ic_cloud_download_white_24px.svg"),
            SharedString::from("img/telegram-plane.png"),
        ];
        entries.extend(gpui_kit::assets::Assets.list(path)?);
        Ok(entries)
    }
}
