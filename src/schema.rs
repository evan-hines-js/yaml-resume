//! What a resume's YAML may say. A field that is misspelled or not known is
//! refused, never dropped in silence.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resume {
    pub name: String,
    pub title: String,
    pub contact: Contact,
    pub summary: String,
    #[serde(default)]
    pub experience: Vec<Experience>,
    #[serde(default)]
    pub education: Vec<Education>,
    #[serde(default)]
    pub skills: Vec<Skill>,
    #[serde(default)]
    pub projects: Vec<Project>,
    #[serde(default)]
    pub certifications: Vec<Honor>,
    #[serde(default)]
    pub awards: Vec<Honor>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contact {
    pub email: Option<String>,
    pub phone: Option<String>,
    pub location: Option<String>,
    #[serde(default)]
    pub links: Vec<Link>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Experience {
    pub company: String,
    pub role: String,
    pub dates: String,
    pub highlights: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Education {
    pub school: String,
    pub degree: String,
    pub gpa: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    pub category: String,
    pub items: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub name: String,
    pub url: Option<Link>,
    pub description: String,
    #[serde(default)]
    pub highlights: Vec<String>,
}

/// A certification or an award.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Honor {
    pub name: String,
    pub date: Option<String>,
}

/// An `https://` address: the only kind the page links to.
#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct Link(String);

impl Link {
    const SCHEME: &str = "https://";

    pub fn url(&self) -> &str {
        &self.0
    }

    /// The address as a person reads it.
    pub fn label(&self) -> &str {
        &self.0[Self::SCHEME.len()..]
    }
}

impl TryFrom<String> for Link {
    type Error = String;

    fn try_from(url: String) -> Result<Self, Self::Error> {
        match url.strip_prefix(Self::SCHEME) {
            Some(rest) if !rest.is_empty() => Ok(Self(url)),
            _ => Err(format!("{url:?} is not an https:// address")),
        }
    }
}
