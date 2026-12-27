use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Repository {
    pub id: i64,
    pub name: String,
    pub full_name: String,
    pub description_text: Option<String>,
    #[serde(rename = "htmlURL")]
    pub html_url: String,
    pub stars: i64,
    pub forks: i64,
    pub language: Option<String>,
    pub topics: Vec<String>,
    pub owner_login: String,
    #[serde(rename = "ownerAvatarURL")]
    pub owner_avatar_url: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub pushed_at: Option<DateTime<Utc>>,
    pub starred_at: Option<DateTime<Utc>>,
    pub manual_category_id: Option<String>,
    pub notes: String,
    pub last_viewed_at: Option<DateTime<Utc>>,
}

pub const UNCATEGORIZED: &str = "__uncategorized__";

// Automatic classification uses the first matching rule in this order.
pub const CATEGORIES: &[(&str, &[&str])] = &[
    (
        "web",
        &[
            "web应用",
            "web",
            "website",
            "frontend",
            "react",
            "vue",
            "angular",
        ],
    ),
    (
        "mobile",
        &[
            "移动应用",
            "mobile",
            "android",
            "ios",
            "flutter",
            "react-native",
        ],
    ),
    (
        "desktop",
        &["桌面应用", "desktop", "electron", "gui", "qt", "gtk"],
    ),
    (
        "database",
        &[
            "数据库",
            "database",
            "sql",
            "nosql",
            "mongodb",
            "mysql",
            "postgresql",
        ],
    ),
    (
        "ai",
        &[
            "ai工具",
            "ai",
            "ml",
            "machine learning",
            "deep learning",
            "neural",
        ],
    ),
    (
        "devtools",
        &[
            "开发工具",
            "tool",
            "cli",
            "build",
            "deploy",
            "debug",
            "test",
            "automation",
        ],
    ),
    (
        "security",
        &[
            "安全工具",
            "security",
            "encryption",
            "auth",
            "vulnerability",
        ],
    ),
    (
        "game",
        &["游戏", "game", "gaming", "unity", "unreal", "godot"],
    ),
    (
        "design",
        &["设计工具", "design", "ui", "ux", "graphics", "image"],
    ),
    (
        "productivity",
        &[
            "效率工具",
            "productivity",
            "note",
            "todo",
            "calendar",
            "task",
        ],
    ),
    (
        "education",
        &["教育学习", "education", "learning", "tutorial", "course"],
    ),
    (
        "social",
        &["社交网络", "social", "chat", "messaging", "communication"],
    ),
    (
        "analytics",
        &["数据分析", "analytics", "data", "visualization", "chart"],
    ),
];

impl Repository {
    fn metadata(&self) -> String {
        [
            &self.name,
            &self.full_name,
            self.description_text.as_deref().unwrap_or_default(),
            self.language.as_deref().unwrap_or_default(),
            &self.topics.join(" "),
        ]
        .join(" ")
        .to_lowercase()
    }

    pub fn category(&self) -> &str {
        if let Some(id) = self
            .manual_category_id
            .as_deref()
            .filter(|id| !id.is_empty())
        {
            return id;
        }
        let text = self.metadata();
        CATEGORIES
            .iter()
            .find(|(_, keywords)| keywords.iter().any(|word| text.contains(word)))
            .map_or(UNCATEGORIZED, |(id, _)| id)
    }
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Sort {
    #[default]
    Stars,
    Starred,
    Updated,
    Name,
}

#[derive(Default)]
pub struct Filter {
    pub query: String,
    pub category: Option<&'static str>,
    pub language: Option<String>,
    pub sort: Sort,
    pub ascending: bool,
}

impl Filter {
    pub fn results(&self, repos: &[Repository]) -> Vec<usize> {
        let query = self.query.to_lowercase();
        let mut rows = Vec::new();
        for (index, repo) in repos.iter().enumerate() {
            if self.category.is_some_and(|id| id != repo.category()) {
                continue;
            }
            if self.language.is_some() && self.language != repo.language {
                continue;
            }
            if !query.is_empty() {
                let text = format!("{} {}", repo.metadata(), repo.notes.to_lowercase());
                if !query.split_whitespace().all(|term| text.contains(term)) {
                    continue;
                }
            }
            rows.push(index);
        }

        let names: Vec<_> = repos.iter().map(|r| r.full_name.to_lowercase()).collect();
        rows.sort_unstable_by(|&i, &j| {
            let (a, b) = (&repos[i], &repos[j]);
            let order = match self.sort {
                Sort::Stars => a.stars.cmp(&b.stars),
                Sort::Starred => match (a.starred_at, b.starred_at) {
                    (None, Some(_)) => return Ordering::Greater,
                    (Some(_), None) => return Ordering::Less,
                    (a, b) => a.cmp(&b),
                },
                Sort::Updated => a
                    .pushed_at
                    .unwrap_or(a.updated_at)
                    .cmp(&b.pushed_at.unwrap_or(b.updated_at)),
                Sort::Name => names[i].cmp(&names[j]),
            };
            let order = if self.ascending {
                order
            } else {
                order.reverse()
            };
            order
                .then_with(|| names[i].cmp(&names[j]))
                .then_with(|| a.id.cmp(&b.id))
        });
        rows
    }
}
