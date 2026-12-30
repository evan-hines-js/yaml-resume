//! The resume as a page: its header, then its sections in order.

use crate::html::Html;
use crate::schema::{Contact, Honor, Link, Resume};

const CSS: &str = include_str!("style.css");

pub fn render(resume: &Resume) -> String {
    Html::page(&resume.name, CSS, |html| {
        html.element("header", "", |html| {
            html.element("h1", "", |html| html.text(&resume.name));
            html.element("p", "title", |html| html.text(&resume.title));
            contact(html, &resume.contact);
            html.element("p", "summary", |html| html.text(&resume.summary));
        });
        section(
            html,
            "Experience",
            "experience",
            &resume.experience,
            |html, job| {
                entry(
                    html,
                    &Entry {
                        heading: &job.company,
                        date: Some(&job.dates),
                        detail: &job.role,
                        highlights: &job.highlights,
                        ..Entry::default()
                    },
                );
            },
        );
        section(
            html,
            "Projects",
            "projects",
            &resume.projects,
            |html, project| {
                entry(
                    html,
                    &Entry {
                        heading: &project.name,
                        link: project.url.as_ref(),
                        detail: &project.description,
                        highlights: &project.highlights,
                        ..Entry::default()
                    },
                );
            },
        );
        section(html, "Skills", "skills", &resume.skills, |html, skill| {
            html.element("div", "skill", |html| {
                html.element("strong", "", |html| html.text(&skill.category));
                html.element("span", "", |html| html.text(&skill.items.join(", ")));
            });
        });
        section(
            html,
            "Education",
            "education",
            &resume.education,
            |html, school| {
                let detail = match &school.gpa {
                    Some(gpa) => format!("{} · GPA {gpa}", school.degree),
                    None => school.degree.clone(),
                };
                entry(
                    html,
                    &Entry {
                        heading: &school.school,
                        detail: &detail,
                        ..Entry::default()
                    },
                );
            },
        );
        section(
            html,
            "Certifications",
            "honors",
            &resume.certifications,
            honor,
        );
        section(html, "Awards", "honors", &resume.awards, honor);
    })
}

/// A titled section of `items`, or nothing when there are none.
fn section<T>(
    html: &mut Html,
    title: &str,
    class: &'static str,
    items: &[T],
    each: impl Fn(&mut Html, &T),
) {
    if items.is_empty() {
        return;
    }
    html.element("section", class, |html| {
        html.element("h2", "", |html| html.text(title));
        for item in items {
            each(html, item);
        }
    });
}

/// A job, a project, a school, a certification or an award.
#[derive(Default)]
struct Entry<'a> {
    heading: &'a str,
    link: Option<&'a Link>,
    date: Option<&'a str>,
    detail: &'a str,
    highlights: &'a [String],
}

fn entry(html: &mut Html, entry: &Entry) {
    html.element("article", "", |html| {
        html.element("div", "heading", |html| {
            html.element("h3", "", |html| match entry.link {
                Some(link) => html.link(link.url(), entry.heading),
                None => html.text(entry.heading),
            });
            if let Some(date) = entry.date {
                html.element("span", "date", |html| html.text(date));
            }
        });
        if !entry.detail.is_empty() {
            html.element("p", "detail", |html| html.text(entry.detail));
        }
        list(html, entry.highlights, |html, highlight| {
            html.text(highlight)
        });
    });
}

fn honor(html: &mut Html, honor: &Honor) {
    entry(
        html,
        &Entry {
            heading: &honor.name,
            date: honor.date.as_deref(),
            ..Entry::default()
        },
    );
}

fn contact(html: &mut Html, contact: &Contact) {
    let plain = [&contact.phone, &contact.location];
    html.element("div", "contact", |html| {
        if let Some(email) = &contact.email {
            let mail = format!("mailto:{email}");
            html.element("span", "", |html| html.link(&mail, email));
        }
        for text in plain.into_iter().flatten() {
            html.element("span", "", |html| html.text(text));
        }
        for link in &contact.links {
            html.element("span", "", |html| html.link(link.url(), link.label()));
        }
    });
}

fn list<T>(html: &mut Html, items: &[T], each: impl Fn(&mut Html, &T)) {
    if items.is_empty() {
        return;
    }
    html.element("ul", "", |html| {
        for item in items {
            html.element("li", "", |html| each(html, item));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEAST: &str = "name: A\ntitle: B\ncontact: {email: a@example.com}\nsummary: C\n";

    fn page(yaml: &str) -> Result<String, serde_yaml::Error> {
        serde_yaml::from_str(yaml).map(|resume| render(&resume))
    }

    #[test]
    fn the_committed_page_is_the_committed_resume() {
        let page = page(include_str!("../resume.yaml")).unwrap();
        assert!(
            page == include_str!("../resume.html"),
            "run: cargo run -- resume.yaml"
        );
    }

    #[test]
    fn text_is_escaped_wherever_it_goes() {
        let bad = "<script>\"&";
        let yaml = format!(
            "{LEAST}awards: [{{name: '{bad}', date: '{bad}'}}]\n\
             projects: [{{name: '{bad}', url: 'https://{bad}', description: '{bad}', highlights: ['{bad}']}}]\n"
        );
        let page = page(&yaml).unwrap();
        assert!(!page.contains("<script>"));
        assert_eq!(page.matches("&lt;script&gt;&quot;&amp;").count(), 6);
    }

    #[test]
    fn an_email_is_a_link_where_there_is_one() {
        assert!(
            page(LEAST)
                .unwrap()
                .contains("href=\"mailto:a@example.com\"")
        );
        let without = LEAST.replace("email: a@example.com", "location: C");
        assert!(!page(&without).unwrap().contains("mailto:"));
    }

    #[test]
    fn a_section_with_nothing_in_it_is_left_out() {
        assert!(!page(LEAST).unwrap().contains("<section"));
    }

    #[test]
    fn a_misspelled_field_or_a_link_that_is_not_https_is_refused() {
        for (more, says) in [
            ("experiense: []\n", "experiense"),
            (
                "projects: [{name: X, url: 'javascript:alert(1)', description: Y}]\n",
                "https://",
            ),
        ] {
            let refused = page(&format!("{LEAST}{more}")).unwrap_err().to_string();
            assert!(refused.contains(says), "{refused}");
        }
    }
}
