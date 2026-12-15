//! A passenger display combines a validated topology with the current train state.
mod error;
mod manifest;
mod model;
mod render;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{MetroTopology, ServiceManifest, resolve_services};

pub use error::PidsRenderError;
pub use manifest::{Display as PidsDisplay, Labels as PidsLabels};
use manifest::{Line, Screen};

/// A single display state referring to one service and one directed pattern.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct PidsManifest {
    pub service: String,
    pub pattern: String,
    pub next: String,
    #[serde(default, skip_serializing_if = "is_default")]
    pub display: PidsDisplay,
    #[serde(default, skip_serializing_if = "is_default")]
    pub labels: PidsLabels,
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    value == &T::default()
}

/// Render one on-board passenger information screen as editable SVG.
pub fn render_pids_svg(
    topology: &MetroTopology,
    services: &ServiceManifest,
    pids: &PidsManifest,
) -> Result<String, PidsRenderError> {
    render::render(&pids.resolve(topology, services)?)
}

impl PidsManifest {
    pub fn from_yaml(input: &str) -> Result<Self, serde_yaml::Error> {
        serde_yaml::from_str(input)
    }

    pub fn to_yaml(&self) -> Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self)
    }

    pub fn from_json(input: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(input)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    fn resolve(
        &self,
        topology: &MetroTopology,
        services: &ServiceManifest,
    ) -> Result<Screen, PidsRenderError> {
        let network = resolve_services(topology, services)?;
        let service = network
            .services
            .get(&self.service)
            .ok_or_else(|| PidsRenderError::UnknownService(self.service.clone()))?;
        let pattern =
            service
                .patterns
                .get(&self.pattern)
                .ok_or_else(|| PidsRenderError::UnknownPattern {
                    service: self.service.clone(),
                    pattern: self.pattern.clone(),
                })?;
        let next = pattern
            .stops
            .iter()
            .position(|&i| pattern.traversal[i] == self.next)
            .ok_or_else(|| PidsRenderError::UnknownNext(self.next.clone()))?;

        // The diagram indexes passenger stops. The current line and transfers
        // depend on the actual edges adjoining that stop, including express runs.
        let at = pattern.stops[next];
        let incoming = at.checked_sub(1).map(|i| &pattern.intervals[i]);
        let outgoing = pattern.intervals.get(at);
        let current = incoming
            .or(outgoing)
            .expect("resolved patterns have at least one interval");
        let lang = &topology.options.languages.primary;
        let stations: HashMap<_, _> = topology.stations.iter().map(|s| (&s.id, s)).collect();
        let stops = pattern
            .stops
            .iter()
            .map(|&i| stations[&pattern.traversal[i]].names[lang][0].clone())
            .collect();
        let badge = |l: &crate::TopologyLine| Line {
            name: l.names[lang][0].clone(),
            color: l.color.clone(),
        };
        let line = match &service.identity {
            Some(identity) => Line {
                name: identity.names[lang][0].clone(),
                color: identity.color.clone(),
            },
            None => badge(
                topology
                    .lines
                    .iter()
                    .find(|l| &l.id == current)
                    .expect("validated interval line"),
            ),
        };
        let interchanges = topology
            .lines
            .iter()
            .filter(|other| {
                Some(&other.id) != incoming
                    && Some(&other.id) != outgoing
                    && other
                        .paths
                        .iter()
                        .any(|path| path.stations.contains(&self.next))
            })
            .map(badge)
            .collect();
        Ok(Screen {
            line,
            next,
            stops,
            interchanges,
            display: self.display.clone(),
            labels: self.labels.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn services() -> ServiceManifest {
        ServiceManifest::from_yaml(include_str!("../tests/fixtures/services.yaml")).unwrap()
    }

    fn topology() -> MetroTopology {
        MetroTopology::from_yaml(include_str!("../tests/fixtures/topology.yaml")).unwrap()
    }

    fn screen(yaml: &str) -> PidsManifest {
        PidsManifest::from_yaml(yaml).unwrap()
    }

    #[test]
    fn minimal_screen_round_trips_and_uses_shared_network() {
        let yaml = include_str!("../examples/hk/pids.yaml");
        let spec = screen(yaml);
        assert_eq!(spec.to_yaml().unwrap(), yaml);
        let json = spec.to_json().unwrap();
        assert_eq!(PidsManifest::from_json(&json).unwrap(), spec);
        let hk = MetroTopology::from_yaml(include_str!("../examples/hk/topology.yaml")).unwrap();
        let catalogue =
            ServiceManifest::from_yaml(include_str!("../examples/hk/services.yaml")).unwrap();
        let svg = render_pids_svg(&hk, &catalogue, &spec).unwrap();
        assert_eq!(svg, include_str!("../examples/hk/pids.yaml.svg"));
        let doc = roxmltree::Document::parse(&svg).unwrap();
        for name in [
            "East Rail Line",
            "Hung Hom",
            "Tuen Ma Line",
            "Terminus: Admiralty",
        ] {
            assert!(doc.descendants().any(|n| n.text() == Some(name)));
        }
        for extra in [
            "line: green",
            "route: southeast",
            "labels: {line: Line}",
            "topology: map.yaml",
            "stations: [north, west]",
            "stops: []",
        ] {
            assert!(serde_yaml::from_str::<PidsManifest>(&format!("{yaml}{extra}")).is_err());
        }
    }

    #[test]
    fn berlin_screen_shows_alexanderplatz_connections_in_german() {
        let berlin =
            MetroTopology::from_yaml(include_str!("../examples/berlin/topology.yaml")).unwrap();
        let catalogue =
            ServiceManifest::from_yaml(include_str!("../examples/berlin/services.yaml")).unwrap();
        let spec = screen(include_str!("../examples/berlin/pids.yaml"));
        let svg = render_pids_svg(&berlin, &catalogue, &spec).unwrap();
        assert_eq!(svg, include_str!("../examples/berlin/pids.yaml.svg"));
        let doc = roxmltree::Document::parse(&svg).unwrap();
        for text in [
            "Nächster Halt",
            "Alexanderplatz",
            "Endstation: Hauptbahnhof",
            "U2",
            "U8",
        ] {
            assert!(doc.descendants().any(|n| n.text() == Some(text)));
        }
    }

    #[test]
    fn rejects_invalid_selections() {
        for spec in [
            "service: green\npattern: missing\nnext: centre",
            "service: green\npattern: southeast\nnext: west",
            "service: green\npattern: express\nnext: upper-west",
            "service: missing\npattern: southeast\nnext: north",
            "service: green\npattern: southeast\nnext: north\ndisplay: {width: 0}",
        ] {
            assert!(
                render_pids_svg(&topology(), &services(), &screen(spec)).is_err(),
                "{spec}"
            );
        }
    }

    #[test]
    fn ordinary_station_uses_primary_label_and_escapes_xml() {
        let mut net = topology();
        net.stations[0]
            .names
            .insert("en".into(), vec!["中央 & <North>".into(), "Alias".into()]);
        let svg = render_pids_svg(
            &net,
            &services(),
            &screen("service: green\npattern: southeast\nnext: north"),
        )
        .unwrap();
        let doc = roxmltree::Document::parse(&svg).unwrap();
        assert!(
            doc.descendants()
                .any(|n| n.text() == Some("中央 & <North>"))
        );
        assert!(!svg.contains("Interchange for") && !svg.contains("Alias"));
    }

    #[test]
    fn switches_after_junction_and_excludes_both_through_lines() {
        let mut net = topology();
        let mut other = net.lines[0].clone();
        other.id = "other".into();
        other.names.insert("en".into(), vec!["Other".into()]);
        net.lines.push(other);
        let catalogue = services();
        let at = |next: &str| {
            screen(&format!("service: through\npattern: east\nnext: {next}"))
                .resolve(&net, &catalogue)
                .unwrap()
        };
        assert_eq!(at("north").line.name, "Green Line");
        let junction = at("centre-west");
        assert_eq!(junction.line.name, "Green Line");
        assert_eq!(junction.line.color, "#15C76F");
        assert_eq!(junction.interchanges.len(), 1);
        assert_eq!(junction.interchanges[0].name, "Other");
        assert_eq!(at("centre").line.name, "Orange Line");
        assert_eq!(at("centre").line.color, "#FFAE00");
        assert_eq!(at("far-east").line.name, "Orange Line");
    }

    #[test]
    fn independent_service_keeps_primary_name_and_color_across_lines() {
        let mut net = topology();
        net.options.languages.set.insert("de".into());
        net.options.languages.primary = "de".into();
        for station in &mut net.stations {
            station
                .names
                .insert("de".into(), vec![format!("Ort {}", station.id)]);
        }
        for line in &mut net.lines {
            line.names
                .insert("de".into(), vec![format!("Linie {}", line.id)]);
        }
        let catalogue =
            ServiceManifest::from_yaml(&include_str!("../tests/fixtures/services.yaml").replace(
                "title: current-line",
                "title: service\n  names: {en: [D], de: [D-Bahn, D]}\n  colour: '#FF6319'",
            ))
            .unwrap();
        for next in ["upper-west", "centre-west", "centre"] {
            let pids = screen(&format!("service: through\npattern: east\nnext: {next}"));
            let svg = render_pids_svg(&net, &catalogue, &pids).unwrap();
            assert!(svg.contains(">D-Bahn</text>"));
            assert!(svg.contains("fill=\"#FF6319\""));
            assert!(svg.contains("Terminus: Ort far-east"));
        }
    }

    #[test]
    fn express_omits_skips_and_uses_topology_for_transfers_with_partial_catalogue() {
        let mut catalogue = services();
        catalogue.services.truncate(1);
        let svg = render_pids_svg(
            &topology(),
            &catalogue,
            &screen("service: green\npattern: express\nnext: centre-west"),
        )
        .unwrap();
        assert!(svg.contains("Orange Line"));
        assert!(!svg.contains("Upper West") && !svg.contains("Lower Centre"));
        assert_eq!(svg.matches("<circle ").count(), 4);
    }
}
