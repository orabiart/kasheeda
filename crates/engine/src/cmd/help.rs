//! Help → community and project links (the ArtCraft Discord, website, this app's page and its
//! GitHub repository). The commands return the URL; the frontend opens it.

use serde_json::{Value, json};

use super::{CommandSpec, Result, always, cmd};

/// The app's id on getartcraft.com and GitHub.
pub const APP_ID: &str = "vectorcraft";
pub const WEBSITE_URL: &str = "https://github.com/orabiart/kasheeda";

/// This app's releases, where a new build is downloaded.
pub fn app_page_url() -> String {
    format!("{WEBSITE_URL}/releases")
}

/// This app's source repository.
pub fn github_url() -> String {
    WEBSITE_URL.to_string()
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "help.website", "Kasheeda on GitHub", ["Help"], None, "{} → {url}", always, |_, _| url(WEBSITE_URL.into())),
        cmd!(query "help.appPage", "Kasheeda releases", ["Help"], None, "{} → {url} this app's page", always, |_, _| url(app_page_url())),
        cmd!(query "help.github", "Source code on GitHub", ["Help"], None, "{} → {url} source code, issues and releases", always, |_, _| url(github_url())),
        cmd!(query "help.links", "Links", [], None, "{} → {website, appPage, github}", always, |_, _| {
            Ok(json!({ "website": WEBSITE_URL, "appPage": app_page_url(), "github": github_url() }))
        }),
    ]
}

fn url(u: String) -> Result<Value> {
    Ok(json!({ "url": u }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    #[test]
    fn links() {
        let mut s = Session::new();
        assert_eq!(s.execute("help.appPage", &json!({})).unwrap()["url"], "https://github.com/orabiart/kasheeda/releases");
        assert_eq!(s.execute("help.github", &json!({})).unwrap()["url"], "https://github.com/orabiart/kasheeda");
        assert_eq!(s.execute("help.links", &json!({})).unwrap()["website"], "https://github.com/orabiart/kasheeda");
    }
}
