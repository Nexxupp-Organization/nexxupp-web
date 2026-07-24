use crate::i18n::strip_locale_prefix;

#[derive(Clone)]
pub struct SubLink {
    pub name_key: &'static str,
    pub href: &'static str,
}

#[derive(Clone)]
pub struct NavLink {
    pub name_key: &'static str,
    pub href: &'static str,
    pub children: Vec<SubLink>,
}

/// Primary nav with varied dummy sublink counts so the Apple sheet height morph is easy to visualize.
pub fn main_links() -> Vec<NavLink> {
    vec![
        // Short sheet (2)
        NavLink {
            name_key: "nav.home",
            href: "/",
            children: vec![
                SubLink {
                    name_key: "nav.sub.overview",
                    href: "/",
                },
                SubLink {
                    name_key: "nav.sub.whats_new",
                    href: "/news",
                },
            ],
        },
        // Medium (5)
        NavLink {
            name_key: "nav.about",
            href: "/about",
            children: vec![
                SubLink {
                    name_key: "nav.sub.our_story",
                    href: "/about/story",
                },
                SubLink {
                    name_key: "nav.sub.team",
                    href: "/about/team",
                },
                SubLink {
                    name_key: "nav.sub.careers",
                    href: "/about/careers",
                },
                SubLink {
                    name_key: "nav.sub.culture",
                    href: "/about/culture",
                },
                SubLink {
                    name_key: "nav.sub.press",
                    href: "/about/press",
                },
            ],
        },
        // Medium-short (4)
        NavLink {
            name_key: "nav.news",
            href: "/news",
            children: vec![
                SubLink {
                    name_key: "nav.sub.latest",
                    href: "/news",
                },
                SubLink {
                    name_key: "nav.sub.product_updates",
                    href: "/news/product",
                },
                SubLink {
                    name_key: "nav.sub.research",
                    href: "/news/research",
                },
                SubLink {
                    name_key: "nav.sub.events",
                    href: "/news/events",
                },
            ],
        },
        // Tall sheet (8) — best for height morph demo
        NavLink {
            name_key: "nav.products",
            href: "/products",
            children: vec![
                SubLink {
                    name_key: "nav.sub.all_products",
                    href: "/products",
                },
                SubLink {
                    name_key: "nav.sub.calendar",
                    href: "/products/calendar",
                },
                SubLink {
                    name_key: "nav.sub.workspace",
                    href: "/products/workspace",
                },
                SubLink {
                    name_key: "nav.sub.analytics",
                    href: "/products/analytics",
                },
                SubLink {
                    name_key: "nav.sub.automations",
                    href: "/products/automations",
                },
                SubLink {
                    name_key: "nav.sub.integrations",
                    href: "/products/integrations",
                },
                SubLink {
                    name_key: "nav.sub.security",
                    href: "/products/security",
                },
                SubLink {
                    name_key: "nav.sub.api",
                    href: "/products/api",
                },
            ],
        },
        // Short-medium (3)
        NavLink {
            name_key: "nav.contact",
            href: "/contact",
            children: vec![
                SubLink {
                    name_key: "nav.sub.support",
                    href: "/contact/support",
                },
                SubLink {
                    name_key: "nav.sub.sales",
                    href: "/contact/sales",
                },
                SubLink {
                    name_key: "nav.sub.partners",
                    href: "/contact/partners",
                },
            ],
        },
        // Medium-tall (6)
        NavLink {
            name_key: "nav.pricing",
            href: "/pricing",
            children: vec![
                SubLink {
                    name_key: "nav.sub.plans",
                    href: "/pricing/plans",
                },
                SubLink {
                    name_key: "nav.sub.enterprise",
                    href: "/pricing/enterprise",
                },
                SubLink {
                    name_key: "nav.sub.startup",
                    href: "/pricing/startup",
                },
                SubLink {
                    name_key: "nav.sub.compare",
                    href: "/pricing/compare",
                },
                SubLink {
                    name_key: "nav.sub.billing",
                    href: "/pricing/billing",
                },
                SubLink {
                    name_key: "nav.sub.faq",
                    href: "/pricing/faq",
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
            .any(|child| is_active_path(current, child.href))
}
