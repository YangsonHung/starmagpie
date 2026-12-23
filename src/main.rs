mod credentials;
mod github;
mod library;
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
    let api = github::GitHub::new().map_err(|_| t!("error-network").to_string())?;
    let app = Store::open()
        .and_then(|store| ui::StarMagpie::new(store, api))
        .map_err(|_| t!("error-storage").to_string())?;
    let options = Options::new("StarMagpie")
        .size(1360, 840)
        .min_size(1080, 680)
        .centered()
        .integrated_title_bar(true)
        .themes(ui::theme(false), ui::theme(true))
        .appearance(app.appearance);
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
