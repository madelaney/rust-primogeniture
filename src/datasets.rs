#![allow(dead_code)]

use crate::model::{Heir, Heirs};

pub fn normal_set<'a>() -> Heirs<'a> {
  vec![
    Heir {
      name: "Jaehaerys I",
      birthdate: "0034-01-01",
      parent: None,
    },
    Heir {
      name: "Aemon",
      birthdate: "0055-03-12",
      parent: Some("Jaehaerys I"),
    },
    Heir {
      name: "Baelon",
      birthdate: "0057-06-02",
      parent: Some("Jaehaerys I"),
    },
    Heir {
      name: "Rhaenys",
      birthdate: "0074-09-07",
      parent: Some("Aemon"),
    },
    Heir {
      name: "Viserys I",
      birthdate: "0077-01-01",
      parent: Some("Baelon"),
    },
    Heir {
      name: "Daemon",
      birthdate: "0081-04-05",
      parent: Some("Baelon"),
    },
    // Generation 4
    Heir {
      name: "Laena",
      birthdate: "0092-02-14",
      parent: Some("Rhaenys"),
    },
    Heir {
      name: "Laenor",
      birthdate: "0094-11-21",
      parent: Some("Rhaenys"),
    },
    Heir {
      name: "Rhaenyra",
      birthdate: "0097-01-01",
      parent: Some("Viserys I"),
    },
    Heir {
      name: "Aegon II",
      birthdate: "0107-01-01",
      parent: Some("Viserys I"),
    },
    Heir {
      name: "Helaena",
      birthdate: "0109-05-18",
      parent: Some("Viserys I"),
    },
    Heir {
      name: "Aemond",
      birthdate: "0110-08-22",
      parent: Some("Viserys I"),
    },
    Heir {
      name: "Daeron",
      birthdate: "0112-12-10",
      parent: Some("Viserys I"),
    },
    Heir {
      name: "Jacaerys",
      birthdate: "0114-01-01",
      parent: Some("Rhaenyra"),
    },
    Heir {
      name: "Lucerys",
      birthdate: "0115-03-15",
      parent: Some("Rhaenyra"),
    },
    Heir {
      name: "Joffrey",
      birthdate: "0117-07-20",
      parent: Some("Rhaenyra"),
    },
    Heir {
      name: "Aegon III",
      birthdate: "0120-02-01",
      parent: Some("Rhaenyra"),
    },
    Heir {
      name: "Viserys II",
      birthdate: "0122-06-30",
      parent: Some("Rhaenyra"),
    },
    Heir {
      name: "Jaehaerys",
      birthdate: "0119-04-10",
      parent: Some("Aegon II"),
    },
    Heir {
      name: "Maelor",
      birthdate: "0121-09-09",
      parent: Some("Aegon II"),
    },
    Heir {
      name: "Baela",
      birthdate: "0116-01-15",
      parent: Some("Daemon"),
    },
    Heir {
      name: "Rhaena",
      birthdate: "0117-05-12",
      parent: Some("Daemon"),
    },
  ]
}

pub fn deep_set<'a>() -> Heirs<'a> {
  vec![
    // Generation 1
    Heir {
      name: "Aegon I",
      birthdate: "0001-01-01",
      parent: None,
    },
    // Generation 2
    Heir {
      name: "Aenys I",
      birthdate: "0027-03-12",
      parent: Some("Aegon I"),
    },
    Heir {
      name: "Maegor I",
      birthdate: "0029-06-15",
      parent: Some("Aegon I"),
    },
    // Generation 3
    Heir {
      name: "Rhaena",
      birthdate: "0042-02-10",
      parent: Some("Aenys I"),
    },
    Heir {
      name: "Aegon the Uncrowned",
      birthdate: "0040-01-20",
      parent: Some("Aenys I"),
    },
    Heir {
      name: "Viserys",
      birthdate: "0043-08-05",
      parent: Some("Aenys I"),
    },
    Heir {
      name: "Jaehaerys I",
      birthdate: "0047-12-01",
      parent: Some("Aenys I"),
    },
    // Generation 4
    Heir {
      name: "Aerea",
      birthdate: "0055-04-10",
      parent: Some("Rhaena"),
    },
    Heir {
      name: "Rhaella",
      birthdate: "0057-09-12",
      parent: Some("Rhaena"),
    },
    Heir {
      name: "Aemon",
      birthdate: "0060-03-15",
      parent: Some("Jaehaerys I"),
    },
    Heir {
      name: "Baelon",
      birthdate: "0062-07-20",
      parent: Some("Jaehaerys I"),
    },
    Heir {
      name: "Alyssa",
      birthdate: "0064-11-05",
      parent: Some("Jaehaerys I"),
    },
    Heir {
      name: "Maegelle",
      birthdate: "0066-02-18",
      parent: Some("Jaehaerys I"),
    },
    Heir {
      name: "Vaegon",
      birthdate: "0068-05-30",
      parent: Some("Jaehaerys I"),
    },
    Heir {
      name: "Daella",
      birthdate: "0070-08-14",
      parent: Some("Jaehaerys I"),
    },
    Heir {
      name: "Saera",
      birthdate: "0072-10-22",
      parent: Some("Jaehaerys I"),
    },
    // Generation 5
    Heir {
      name: "Rhaenys",
      birthdate: "0080-01-15",
      parent: Some("Aemon"),
    },
    Heir {
      name: "Viserys I",
      birthdate: "0082-04-01",
      parent: Some("Baelon"),
    },
    Heir {
      name: "Daemon",
      birthdate: "0084-06-12",
      parent: Some("Baelon"),
    },
    Heir {
      name: "Aemma Arryn",
      birthdate: "0083-09-20",
      parent: Some("Daella"),
    },
    Heir {
      name: "Rhaenys II",
      birthdate: "0085-11-10",
      parent: Some("Alyssa"),
    },
    // Generation 6
    Heir {
      name: "Laena",
      birthdate: "0100-02-14",
      parent: Some("Rhaenys"),
    },
    Heir {
      name: "Laenor",
      birthdate: "0102-05-21",
      parent: Some("Rhaenys"),
    },
    Heir {
      name: "Rhaenyra",
      birthdate: "0105-01-01",
      parent: Some("Viserys I"),
    },
    Heir {
      name: "Aegon II",
      birthdate: "0110-03-15",
      parent: Some("Viserys I"),
    },
    Heir {
      name: "Helaena",
      birthdate: "0112-07-20",
      parent: Some("Viserys I"),
    },
    Heir {
      name: "Aemond",
      birthdate: "0114-09-10",
      parent: Some("Viserys I"),
    },
    Heir {
      name: "Daeron",
      birthdate: "0116-12-01",
      parent: Some("Viserys I"),
    },
    Heir {
      name: "Baela",
      birthdate: "0108-04-05",
      parent: Some("Daemon"),
    },
    Heir {
      name: "Rhaena II",
      birthdate: "0110-08-18",
      parent: Some("Daemon"),
    },
    // Generation 7
    Heir {
      name: "Jacaerys",
      birthdate: "0120-01-01",
      parent: Some("Rhaenyra"),
    },
    Heir {
      name: "Lucerys",
      birthdate: "0122-03-10",
      parent: Some("Rhaenyra"),
    },
    Heir {
      name: "Joffrey",
      birthdate: "0124-06-15",
      parent: Some("Rhaenyra"),
    },
    Heir {
      name: "Aegon III",
      birthdate: "0126-09-20",
      parent: Some("Rhaenyra"),
    },
    Heir {
      name: "Viserys II",
      birthdate: "0128-11-25",
      parent: Some("Rhaenyra"),
    },
    Heir {
      name: "Jaehaerys II",
      birthdate: "0120-05-01",
      parent: Some("Aegon II"),
    },
    Heir {
      name: "Jaehaera",
      birthdate: "0122-08-12",
      parent: Some("Aegon II"),
    },
    // Additional branches
    Heir {
      name: "Aegon IV",
      birthdate: "0130-01-01",
      parent: Some("Aegon III"),
    },
    Heir {
      name: "Naerys",
      birthdate: "0132-04-15",
      parent: Some("Aegon III"),
    },
    Heir {
      name: "Daeron II",
      birthdate: "0134-07-20",
      parent: Some("Aegon IV"),
    },
  ]
}
