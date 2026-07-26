use crate::api::TagResponse;
use crate::i18n::strip_locale_prefix;

#[derive(Clone)]
pub struct SubLink {
    pub name: String,
    pub href: String,
}

#[derive(Clone)]
pub struct NavLink {
    pub name_key: &'static str,
    pub href: &'static str,
    pub children: Vec<SubLink>,
}

/// Primary nav with varied dummy sublink counts so the Apple sheet height morph is easy to visualize.
pub fn main_links_with_news_tags(tags: &[TagResponse]) -> Vec<NavLink> {
    let mut links = main_links();
    if let Some(news_link) = links.iter_mut().find(|l| l.name_key == "nav.news") {
        let mut children: Vec<SubLink> = vec![SubLink {
            name: "nav.sub.latest".to_string(),
            href: "/news".to_string(),
        }];
        for tag in tags {
            children.push(SubLink {
                name: tag.name.clone(),
                href: format!("/news?tag={}", tag.slug),
            });
        }
        news_link.children = children;
    }
    links
}

pub(crate) fn main_links() -> Vec<NavLink> {
    vec![
        // Short sheet (2)
        NavLink {
            name_key: "nav.home",
            href: "/",
            children: vec![
                SubLink {
                    name: "nav.sub.overview".to_string(),
                    href: "/".to_string(),
                },
                SubLink {
                    name: "nav.sub.whats_new".to_string(),
                    href: "/news".to_string(),
                },
            ],
        },
        // Medium (5)
        NavLink {
            name_key: "nav.company",
            href: "/company",
            children: vec![
                SubLink {
                    name: "nav.sub.about_us".to_string(),
                    href: "/company".to_string(),
                },
                SubLink {
                    name: "nav.sub.careers".to_string(),
                    href: "/company/careers".to_string(),
                },
                SubLink {
                    name: "nav.sub.news".to_string(),
                    href: "/news".to_string(),
                },
                SubLink {
                    name: "nav.sub.stories".to_string(),
                    href: "/company/stories".to_string(),
                },
                SubLink {
                    name: "nav.sub.supply_co".to_string(),
                    href: "/company/supply-co".to_string(),
                },
            ],
        },
        // Medium-short (4)
        NavLink {
            name_key: "nav.news",
            href: "/news",
            children: vec![
                SubLink {
                    name: "nav.sub.latest".to_string(),
                    href: "/news".to_string(),
                },
                SubLink {
                    name: "nav.sub.product_updates".to_string(),
                    href: "/news/product".to_string(),
                },
                SubLink {
                    name: "nav.sub.research".to_string(),
                    href: "/news/research".to_string(),
                },
                SubLink {
                    name: "nav.sub.events".to_string(),
                    href: "/news/events".to_string(),
                },
            ],
        },
        // Tall sheet (8) — best for height morph demo
        NavLink {
            name_key: "nav.products",
            href: "/products",
            children: vec![
                SubLink {
                    name: "nav.sub.all_products".to_string(),
                    href: "/products".to_string(),
                },
                SubLink {
                    name: "nav.sub.calendar".to_string(),
                    href: "/products/calendar".to_string(),
                },
                SubLink {
                    name: "nav.sub.workspace".to_string(),
                    href: "/products/workspace".to_string(),
                },
                SubLink {
                    name: "nav.sub.analytics".to_string(),
                    href: "/products/analytics".to_string(),
                },
                SubLink {
                    name: "nav.sub.automations".to_string(),
                    href: "/products/automations".to_string(),
                },
                SubLink {
                    name: "nav.sub.integrations".to_string(),
                    href: "/products/integrations".to_string(),
                },
                SubLink {
                    name: "nav.sub.security".to_string(),
                    href: "/products/security".to_string(),
                },
                SubLink {
                    name: "nav.sub.api".to_string(),
                    href: "/products/api".to_string(),
                },
            ],
        },
        // Short-medium (3)
        NavLink {
            name_key: "nav.contact",
            href: "/contact",
            children: vec![
                SubLink {
                    name: "nav.sub.support".to_string(),
                    href: "/contact/support".to_string(),
                },
                SubLink {
                    name: "nav.sub.sales".to_string(),
                    href: "/contact/sales".to_string(),
                },
                SubLink {
                    name: "nav.sub.partners".to_string(),
                    href: "/contact/partners".to_string(),
                },
            ],
        },
        // Medium-tall (6)
        NavLink {
            name_key: "nav.pricing",
            href: "/pricing",
            children: vec![
                SubLink {
                    name: "nav.sub.plans".to_string(),
                    href: "/pricing/plans".to_string(),
                },
                SubLink {
                    name: "nav.sub.enterprise".to_string(),
                    href: "/pricing/enterprise".to_string(),
                },
                SubLink {
                    name: "nav.sub.startup".to_string(),
                    href: "/pricing/startup".to_string(),
                },
                SubLink {
                    name: "nav.sub.compare".to_string(),
                    href: "/pricing/compare".to_string(),
                },
                SubLink {
                    name: "nav.sub.billing".to_string(),
                    href: "/pricing/billing".to_string(),
                },
                SubLink {
                    name: "nav.sub.faq".to_string(),
                    href: "/pricing/faq".to_string(),
                },
            ],
        },
    ]
}

pub fn mobile_auth_links(logged_in: bool) -> Vec<NavLink> {
    if logged_in {
        vec![NavLink {
            name_key: "nav.account",
            href: "/account",
            children: vec![],
        }]
    } else {
        vec![
            NavLink {
                name_key: "nav.login",
                href: "/auth",
                children: vec![],
            },
            NavLink {
                name_key: "nav.signup",
                href: "/auth?tab=register",
                children: vec![],
            },
        ]
    }
}

pub fn is_active_path(current: &str, href: &str) -> bool {
    let (stripped, _) = strip_locale_prefix(current);
    let href_path = href.split('?').next().unwrap_or(href);
    if href_path == "/" {
        return stripped == "/";
    }
    stripped == href_path || stripped.starts_with(&format!("{href_path}/"))
}

pub fn link_or_child_active(current: &str, link: &NavLink) -> bool {
    is_active_path(current, link.href)
        || link
            .children
            .iter()
            .any(|child| is_active_path(current, &child.href))
}
