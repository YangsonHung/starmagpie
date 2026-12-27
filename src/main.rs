mod credentials;
mod github;
mod library;
mod preferences;
mod readme;
mod store;
mod ui;

use cpui::{Options, i18n::Translations, t};
use store::Store;

fn translations() -> Translations {
    Translations::new()
        .add("en-US", include_str!("../locales/en-US.ftl"))
        .add("zh-CN", include_str!("../locales/zh-CN.ftl"))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    translations().install();
    let storage_error = |_| t!("error-storage").to_string();
    let store = Store::open().map_err(storage_error)?;
    let api = github::GitHub::new(store.global().map_err(storage_error)?.direct)
        .map_err(|_| t!("error-network").to_string())?;
    let app = ui::StarMagpie::new(store, api).map_err(storage_error)?;
    let options = Options::new("StarMagpie")
        .size(1360, 840)
        .min_size(1080, 680)
        .centered()
        .integrated_title_bar(true);
    let options = app.window_options(options);
    cpui::run(options, app)?;
    Ok(())
}

#[test]
fn bilingual_catalogs_match() {
    let catalogs = translations();
    assert_eq!(catalogs.check(), Vec::<String>::new());
    for file in [
        include_str!("../locales/en-US.ftl"),
        include_str!("../locales/zh-CN.ftl"),
    ] {
        for (category, _) in library::CATEGORIES {
            assert!(file.contains(&format!("category-{category} = ")));
        }
    }
}
