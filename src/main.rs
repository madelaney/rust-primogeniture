mod datasets;
mod model;

use std::env;

use chrono::NaiveDate;
use model::{Heir, Heirs};

pub fn main() {
  let args: Vec<String> = env::args().collect();
  let heirs: Heirs = datasets::deep_set();
  let king = heirs.iter().find(|x| x.parent.is_none());
  let mut ordered: Heirs = Vec::new();

  if let Some(king) = king {
    println!("Our current king is: {king}");
    ordered.append(&mut lineage(&heirs, king));
  }

  if args.len() >= 2 {
    match args[1].parse::<usize>() {
      Ok(i) => {
        let pos = i - 1;
        println!(
          "The {i}{verb} successor would be {item}",
          verb = index_suffix(i),
          item = ordered.get(pos).expect("Unable to find successor")
        );
      }
      Err(e) => println!("ERR: {e}"),
    }
  }
  else {
    for (i, item) in ordered.iter().enumerate() {
      println!("[{idx}] - {item}", idx = i + 1);
    }
  }
}

/// Return the suffix bases on our current successor position.
///
/// * `pos`: The current position
pub fn index_suffix<'a>(pos: usize) -> &'a str {
  if pos == 1 {
    "st"
  }
  else if pos == 2 {
    "nd"
  }
  else if pos == 3 {
    "rd"
  }
  else {
    "th"
  }
}

/// Build the lineage of a given parent
///
/// * `heirs`: List of possible [Heirs]
/// * `parent`: The parent to build [Heirs] from
pub fn lineage<'a>(
  heirs: &'a Heirs<'a>,
  parent: &'a Heir<'a>,
) -> Heirs<'a> {
  let mut list = Vec::new();
  list.push(*parent);

  let mut children: Vec<_> = heirs
    .iter()
    .filter(|entry| entry.parent == Some(parent.name))
    .collect();

  children.sort_by(|a, b| {
    let r_time =
      NaiveDate::parse_from_str(a.birthdate, "%Y-%m-%d").expect("Could not parse birthday");
    let l_time =
      NaiveDate::parse_from_str(b.birthdate, "%Y-%m-%d").expect("Could not parse birthday");
    r_time.cmp(&l_time)
  });

  for child in children {
    list.append(&mut lineage(heirs, child));
  }

  list.clone()
}
