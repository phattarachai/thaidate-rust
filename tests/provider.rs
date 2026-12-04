//! Package registration through the native application lifecycle, and the view filters.

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use thaidate::{Config, service_provider};

fn configure(base_path: &std::path::Path) -> ApplicationBuilder {
    Application::configure()
        .for_testing(base_path)
        .with_providers(|providers| {
            providers.add(service_provider());
        })
}

#[laravel::test]
async fn registers_package_defaults() {
    let app = configure(env!("CARGO_MANIFEST_DIR").as_ref()).create();

    assert_eq!(app.config().section::<Config>().timezone, "Asia/Bangkok");
}

#[laravel::test]
async fn environment_settings_reach_the_config() {
    let app = configure(env!("CARGO_MANIFEST_DIR").as_ref())
        .with_env("THAIDATE_TIMEZONE", "UTC")
        .create();

    assert_eq!(app.config().section::<Config>().timezone, "UTC");
}

#[laravel::test]
async fn application_configuration_overrides_environment_settings() {
    let app = configure(env!("CARGO_MANIFEST_DIR").as_ref())
        .with_env("THAIDATE_TIMEZONE", "UTC")
        .with_config(|config, _| {
            config.section_mut::<Config>().timezone = "Asia/Tokyo".into();
        })
        .create();

    assert_eq!(app.config().section::<Config>().timezone, "Asia/Tokyo");
}

#[cfg(feature = "minijinja")]
mod views {
    use laravel::view::{data, view};

    use super::*;

    fn views(template: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        let directory = root.path().join("resources/views");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("page.html"), template).unwrap();
        root
    }

    async fn render(app: &Application, at: &str) -> String {
        let at = at.to_owned();
        app.scope(async move || {
            view("page", data! { at => at })
                .render()
                .unwrap()
                .as_str()
                .to_owned()
        })
        .await
    }

    #[laravel::test]
    async fn the_thaidate_filter_formats_in_thai_time_by_default() {
        let root = views("{{ at|thaidate }} | {{ at|thaidate(\"%A %-d %b %y %H:%M\") }}");
        let app = configure(root.path()).create();

        // 16:30 UTC is 23:30 in Bangkok.
        assert_eq!(
            render(&app, "2026-10-10T16:30:00Z").await,
            "10 ตุลาคม 2569 | เสาร์ 10 ต.ค. 69 23:30"
        );
    }

    #[laravel::test]
    async fn the_thaidate_filter_takes_a_timezone_digits_and_era() {
        let root = views(
            "{{ at|thaidate(\"%-d %B %Y %H:%M\", tz=\"UTC\") }} | {{ at|thaidate(thai_digits=true) }} | {{ at|thaidate(buddhist_era=false) }}",
        );
        let app = configure(root.path()).create();

        assert_eq!(
            render(&app, "2026-12-31T20:00:00Z").await,
            "31 ธันวาคม 2569 20:00 | ๑ มกราคม ๒๕๗๐ | 1 มกราคม 2027"
        );
    }

    #[laravel::test]
    async fn the_configured_timezone_reaches_the_filter() {
        let root = views("{{ at|thaidate(\"%-d %B %Y\") }}");
        let app = configure(root.path())
            .with_env("THAIDATE_TIMEZONE", "UTC")
            .create();

        assert_eq!(render(&app, "2026-12-31T20:00:00Z").await, "31 ธันวาคม 2569");
    }

    #[laravel::test]
    async fn the_thai_fiscal_year_filter() {
        let root = views("{{ at|thai_fiscal_year }} {{ at|thai_fiscal_year(buddhist_era=false) }}");
        let app = configure(root.path()).create();

        assert_eq!(render(&app, "2026-10-10").await, "2570 2027");
    }

    #[laravel::test]
    async fn the_filters_print_nothing_for_null() {
        let root = views("[{{ none|thaidate }}]");
        let app = configure(root.path()).create();

        let html = app
            .scope(async || {
                view("page", data! { none => () })
                    .render()
                    .unwrap()
                    .as_str()
                    .to_owned()
            })
            .await;
        assert_eq!(html, "[]");
    }
}

#[laravel::test]
#[should_panic(expected = "THAIDATE_TIMEZONE")]
async fn an_unknown_timezone_stops_startup() {
    let app = configure(env!("CARGO_MANIFEST_DIR").as_ref())
        .with_env("THAIDATE_TIMEZONE", "Mars/Olympus")
        .create();
    app.boot().await.unwrap();
}
