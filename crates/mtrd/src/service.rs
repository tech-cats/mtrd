//! Passenger services operating over one or more topology lines.
mod resolve;
mod validation;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{LocalizedNames, manifest_format::canonicalize_yaml};

pub use resolve::resolve_services;
pub use validation::{PatternError, ServiceError};

/// A catalogue may cover just the services needed for a display.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceManifest {
    pub services: Vec<Service>,
}

impl ServiceManifest {
    pub fn from_yaml(input: &str) -> Result<Self, serde_yaml::Error> {
        serde_yaml::from_str(input)
    }

    pub fn to_yaml(&self) -> Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self).map(canonicalize_yaml)
    }

    pub fn from_json(input: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(input)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Service {
    pub id: String,
    /// A single-line service inherits this line's name and colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<ServiceTitle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<LocalizedNames>,
    #[serde(default, alias = "colour", skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub patterns: Vec<ServicePattern>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ServiceTitle {
    CurrentLine,
    Service,
}

/// Patterns have either single-line endpoints or explicit sections.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum ServicePattern {
    SingleLine {
        id: String,
        from: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        via: Vec<String>,
        to: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        skip: Vec<String>,
    },
    Interline {
        id: String,
        sections: Vec<ServiceSection>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        skip: Vec<String>,
    },
}

impl ServicePattern {
    pub fn id(&self) -> &str {
        match self {
            Self::SingleLine { id, .. } | Self::Interline { id, .. } => id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceSection {
    pub line: String,
    pub from: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub via: Vec<String>,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ServiceNetwork {
    pub services: BTreeMap<String, ResolvedService>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedService {
    /// Fixed service branding, or None to follow the current topology line.
    pub identity: Option<ServiceIdentity>,
    pub patterns: BTreeMap<String, ResolvedPattern>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ServiceIdentity {
    pub names: LocalizedNames,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedPattern {
    /// Station IDs in travel order, including pass-through stations.
    pub traversal: Vec<String>,
    /// Topology line ID for each consecutive pair in traversal.
    pub intervals: Vec<String>,
    /// Passenger stops as indices into traversal, in travel order.
    pub stops: Vec<usize>,
}

#[cfg(test)]
mod tests {
    use crate::{MetroTopology, TopologyLine, TopologyPath, TopologyPosition, TopologyStation};

    use super::*;

    fn fixture() -> MetroTopology {
        MetroTopology::from_yaml(include_str!("../tests/fixtures/topology.yaml")).unwrap()
    }

    // Small networks retain only the stations relevant to the operating patterns.
    fn single_line(id: &str, paths: &[&[&str]]) -> MetroTopology {
        let mut topology = fixture();
        let mut stations = BTreeMap::new();
        for &name in paths.iter().flat_map(|path| path.iter()) {
            let x = stations.len() as f64;
            stations.entry(name).or_insert_with(|| TopologyStation {
                id: name.into(),
                names: [("en".into(), vec![name.into()])].into(),
                position: TopologyPosition { x, y: 0.0 },
            });
        }
        topology.stations = stations.into_values().collect();
        topology.lines = vec![TopologyLine {
            id: id.into(),
            names: [("en".into(), vec![id.into()])].into(),
            color: "#123456".into(),
            paths: paths
                .iter()
                .map(|path| TopologyPath {
                    stations: path.iter().map(|s| s.to_string()).collect(),
                    closed: false,
                })
                .collect(),
        }];
        topology
    }

    #[test]
    fn resolves_u5_full_short_and_reverse_patterns() {
        let topology =
            MetroTopology::from_yaml(include_str!("../examples/berlin/topology.yaml")).unwrap();
        let services =
            ServiceManifest::from_yaml(include_str!("../examples/berlin/services.yaml")).unwrap();
        let resolved = resolve_services(&topology, &services).unwrap();
        let patterns = &resolved.services["U5"].patterns;
        let full = &patterns["eastbound"].traversal;
        let short = &patterns["kurzlaeufer"].traversal;
        assert_eq!(full.len(), 26);
        assert_eq!(full.last().unwrap(), "hoenow");
        assert_eq!(short.last().unwrap(), "kaulsdorf-nord");
        assert!(full.starts_with(short));
        assert!(patterns["westbound"].traversal.iter().eq(full.iter().rev()));
    }

    #[test]
    fn resolves_east_rail_branches_and_rejects_ambiguous_traversals() {
        let mut topology =
            MetroTopology::from_yaml(include_str!("../examples/hk/topology.yaml")).unwrap();
        let services =
            ServiceManifest::from_yaml(include_str!("../examples/hk/services.yaml")).unwrap();
        // Overlapping paths on one line still describe a single physical connection.
        let east = topology
            .lines
            .iter_mut()
            .find(|line| line.id == "EAL")
            .unwrap();
        east.paths.push(TopologyPath {
            stations: vec!["HUH".into(), "MKK".into()],
            closed: false,
        });
        let network = resolve_services(&topology, &services).unwrap();
        let patterns = &network.services["EAL"].patterns;
        assert_eq!(
            patterns["LOW-ADM"].traversal,
            [
                "LOW", "SHS", "FAN", "TWO", "TAP", "UNI", "FOT", "SHT", "TAW", "KOT", "MKK", "HUH",
                "EXC", "ADM"
            ]
        );
        assert_eq!(patterns["ADM-LMC"].traversal.last().unwrap(), "LMC");
        assert_eq!(
            patterns["ADM-RAC-TAP"].traversal,
            [
                "ADM", "EXC", "HUH", "MKK", "KOT", "TAW", "SHT", "RAC", "UNI", "TAP"
            ]
        );
        let ambiguous = ServiceManifest::from_yaml(
            "services: [{id: EAL, line: EAL, patterns: [{id: north, from: ADM, to: LOW}]}]",
        )
        .unwrap();
        assert!(matches!(
            resolve_services(&topology, &ambiguous),
            Err(ServiceError::Pattern {
                source: PatternError::Ambiguous,
                ..
            })
        ));
    }

    #[test]
    fn resolves_loop_closure_and_skipped_waypoint() {
        let services = ServiceManifest::from_yaml(
            "
services:
- id: loop
  line: blue-loop
  patterns:
  - {id: around, from: lower-west, via: [west], to: upper-west, skip: [west]}
",
        )
        .unwrap();
        let resolved = resolve_services(&fixture(), &services).unwrap();
        let pattern = &resolved.services["loop"].patterns["around"];
        assert_eq!(pattern.traversal, ["lower-west", "west", "upper-west"]);
        assert_eq!(pattern.intervals, ["blue-loop", "blue-loop"]);
        assert_eq!(pattern.stops, [0, 2]);
    }

    #[test]
    fn rejects_invalid_sections_anchors_and_skips() {
        let yaml = include_str!("../tests/fixtures/services.yaml");
        let topology = fixture();
        for bad in [
            yaml.replace("from: centre-west", "from: centre"),
            yaml.replace("to: far-east", "to: missing"),
            yaml.replace("line: orange", "line: missing"),
            yaml.replace("from: north", "from: south-east"),
            yaml.replace("id: southeast", "id: short"),
            yaml.replace("id: orange", "id: green"),
            yaml.replace("id: east", "id: east\n    skip: [centre-west]"),
            yaml.replace("id: southeast", "id: southeast\n    skip: [north]"),
            yaml.replace("id: southeast", "id: southeast\n    skip: [south-east]"),
            yaml.replace("id: southeast", "id: southeast\n    skip: [west]"),
            yaml.replace(
                "id: southeast",
                "id: southeast\n    skip: [upper-west, upper-west]",
            ),
            yaml.replace("title: current-line", "title: service"),
            yaml.replace(
                "title: current-line",
                "title: service\n  names: {de: [D]}\n  color: '#123456'",
            ),
        ] {
            let spec = ServiceManifest::from_yaml(&bad).unwrap();
            assert!(resolve_services(&topology, &spec).is_err(), "{bad}");
        }
        let disconnected = single_line("green", &[&["a", "b"], &["c", "d"]]);
        let spec = ServiceManifest::from_yaml(
            "services: [{id: s, line: green, patterns: [{id: p, from: a, to: d}]}]",
        )
        .unwrap();
        assert!(matches!(
            resolve_services(&disconnected, &spec),
            Err(ServiceError::Pattern {
                source: PatternError::NoTraversal,
                ..
            })
        ));
    }

    #[test]
    fn strict_schema_and_equivalent_json() {
        let yaml = include_str!("../tests/fixtures/services.yaml");
        let spec = ServiceManifest::from_yaml(yaml).unwrap();
        let json = ServiceManifest::from_json(&spec.to_json().unwrap()).unwrap();
        assert_eq!(json, spec);
        assert_eq!(
            resolve_services(&fixture(), &json),
            resolve_services(&fixture(), &spec)
        );
        for extra in ["unknown: true", "sections: []", "line: orange"] {
            assert!(
                ServiceManifest::from_yaml(
                    &yaml.replace("id: short", &format!("id: short\n    {extra}"))
                )
                .is_err()
            );
        }
        let old = include_str!("../tests/fixtures/topology.yaml")
            .replace("- id: green", "- id: green\n  routes: {}");
        assert!(MetroTopology::from_yaml(&old).is_err());
    }
}
