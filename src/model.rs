#[derive(Copy, Clone, Debug, Ord, PartialOrd, Eq, PartialEq)]
pub struct Heir<'a> {
  pub name: &'a str,
  pub birthdate: &'a str,
  pub parent: Option<&'a str>,
}

pub type Heirs<'a> = Vec<Heir<'a>>;

impl<'a> std::fmt::Display for Heir<'a> {
  fn fmt(
    &self,
    f: &mut std::fmt::Formatter<'_>,
  ) -> std::fmt::Result {
    write!(f, "{} ({})", self.name, self.birthdate)
  }
}
