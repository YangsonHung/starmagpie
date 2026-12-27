use crate::preferences::Size;
use cpui::{Rect, raw_window_handle::HasWindowHandle};
use reqwest::Url;

pub fn open_link(address: &str) -> bool {
    let Some(url) = external_url(address) else {
        return false;
    };
    open::that_detached(url.as_str()).is_ok()
}

fn external_url(address: &str) -> Option<Url> {
    let mut url = Url::parse(address).ok()?;
    if !matches!(url.scheme(), "https" | "http") || url.host_str().is_none() {
        return None;
    }
    if url.host_str() == Some("raw.githubusercontent.com") {
        let mut parts = url.path().trim_matches('/').splitn(4, '/');
        let (Some(owner), Some(repo), Some(branch)) = (parts.next(), parts.next(), parts.next())
        else {
            return Some(url);
        };
        let path = match parts.next() {
            Some(file) => format!("/{owner}/{repo}/blob/{branch}/{file}"),
            None => format!("/{owner}/{repo}/tree/{branch}"),
        };
        let mut mapped = Url::parse("https://github.com").ok()?;
        mapped.set_path(&path);
        mapped.set_fragment(url.fragment());
        url = mapped;
    }
    Some(url)
}

#[derive(Clone, Copy, PartialEq)]
pub struct Style {
    pub dark: bool,
    pub size: Size,
    pub remote_images: bool,
}

fn document(full_name: &str, html: &str, style: Style) -> String {
    let images = if style.remote_images {
        "https: data:"
    } else {
        "data:"
    };
    let font = match style.size {
        Size::Small => 12,
        Size::Standard => 14,
        Size::Large => 17,
    };
    // The name has passed repository_name before making the API request.
    let scheme = if style.dark { "dark" } else { "light" };
    let css = include_str!("readme.css");
    format!(
        r#"<!doctype html>
<html class="{scheme}"><head><meta charset="utf-8">
<meta name="referrer" content="no-referrer">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src {images}; style-src 'unsafe-inline'; base-uri https://raw.githubusercontent.com; form-action 'none'">
<base href="https://raw.githubusercontent.com/{full_name}/HEAD/">
<style>{css} :root {{ font-size: {font}px; }}</style></head><body><article>{html}</article></body></html>"#
    )
}

// A preview belongs to one detail session. Dropping it detaches the native child view.
#[cfg(target_os = "macos")]
pub struct Preview {
    view: wry::WebView,
    bounds: Rect,
    visible: bool,
    style: Style,
}

#[cfg(target_os = "macos")]
fn bounds(rect: Rect) -> wry::Rect {
    wry::Rect {
        position: wry::dpi::LogicalPosition::new(rect.x as f64, rect.y as f64).into(),
        size: wry::dpi::LogicalSize::new(rect.w as f64, rect.h as f64).into(),
    }
}

#[cfg(target_os = "macos")]
impl Preview {
    pub fn new(
        window: &impl HasWindowHandle,
        rect: Rect,
        name: &str,
        html: &str,
        style: Style,
    ) -> Result<Self, ()> {
        let view = wry::WebViewBuilder::new()
            .with_bounds(bounds(rect))
            .with_incognito(true)
            .with_focused(false)
            .with_devtools(false)
            .with_javascript_disabled()
            .with_back_forward_navigation_gestures(false)
            .with_navigation_handler(|url| {
                if url == "about:blank" {
                    return true;
                }
                open_link(&url);
                false
            })
            .with_new_window_req_handler(|url, _| {
                open_link(&url);
                wry::NewWindowResponse::Deny
            })
            .with_html(document(name, html, style))
            .build_as_child(window)
            .map_err(|_| ())?;
        Ok(Self {
            view,
            bounds: rect,
            visible: true,
            style,
        })
    }

    pub fn update(
        &mut self,
        rect: Rect,
        name: &str,
        html: &str,
        visible: bool,
        style: Style,
    ) -> Result<(), ()> {
        if self.visible != visible {
            self.view.set_visible(visible).map_err(|_| ())?;
            self.visible = visible;
        }
        if self.bounds != rect {
            self.view.set_bounds(bounds(rect)).map_err(|_| ())?;
            self.bounds = rect;
        }
        if self.style != style {
            self.view
                .load_html(&document(name, html, style))
                .map_err(|_| ())?;
            self.style = style;
        }
        Ok(())
    }
}

#[cfg(not(target_os = "macos"))]
pub struct Preview;

#[cfg(not(target_os = "macos"))]
impl Preview {
    pub fn new(_: &impl HasWindowHandle, _: Rect, _: &str, _: &str, _: Style) -> Result<Self, ()> {
        Err(())
    }

    pub fn update(&mut self, _: Rect, _: &str, _: &str, _: bool, _: Style) -> Result<(), ()> {
        Err(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_readme_links_preserve_fragments_and_stay_on_github() {
        let base = Url::parse("https://raw.githubusercontent.com/octocat/Atlas/HEAD/").unwrap();
        let link = base.join("docs/get started.md#install").unwrap();
        assert_eq!(
            external_url(link.as_str()).unwrap().as_str(),
            "https://github.com/octocat/Atlas/blob/HEAD/docs/get%20started.md#install"
        );
        assert_eq!(
            external_url(base.join("#intro").unwrap().as_str())
                .unwrap()
                .as_str(),
            "https://github.com/octocat/Atlas/tree/HEAD#intro"
        );
        assert_eq!(
            external_url("https://example.org/").unwrap().as_str(),
            "https://example.org/"
        );
        assert!(external_url("file:///tmp/private").is_none());
        assert!(external_url("javascript:alert(1)").is_none());
    }

    #[test]
    fn preview_document_has_repository_base_and_restrictive_policy() {
        let mut style = Style {
            dark: true,
            size: Size::Standard,
            remote_images: true,
        };
        let page = document("octocat/Atlas", "<h1>Atlas</h1>", style);
        assert!(page.contains("img-src https: data:;"));
        style.remote_images = false;
        style.size = Size::Large;
        let private = document("octocat/Atlas", "", style);
        assert!(private.contains("img-src data:;"));
        assert!(private.contains("font-size: 17px"));
        assert!(page.contains("https://raw.githubusercontent.com/octocat/Atlas/HEAD/"));
        assert!(page.contains("default-src 'none'"));
        assert!(page.contains("<article><h1>Atlas</h1></article>"));
    }
}
