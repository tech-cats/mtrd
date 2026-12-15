use std::collections::{BTreeMap, HashMap, HashSet};

use crate::{MetroTopology, validate_topology};

use super::{
    PatternError, ResolvedPattern, ResolvedService, ServiceError, ServiceManifest, ServiceNetwork,
    ServicePattern, ServiceSection,
};

type Graph<'a> = HashMap<&'a str, Vec<&'a str>>;

/// Validate all supplied services and expand their directed patterns.
pub fn resolve_services(
    topology: &MetroTopology,
    service_manifest: &ServiceManifest,
) -> Result<ServiceNetwork, ServiceError> {
    validate_topology(topology)?;
    if service_manifest.services.is_empty() {
        return Err(ServiceError::EmptyCatalogue);
    }
    let mut graphs = HashMap::new();
    for line in &topology.lines {
        let mut graph = Graph::new();
        for path in &line.paths {
            let successors = path
                .stations
                .iter()
                .skip(1)
                .chain(path.stations.iter().take(usize::from(path.closed)));
            for (a, b) in path.stations.iter().zip(successors) {
                graph.entry(a).or_default().push(b);
                graph.entry(b).or_default().push(a);
            }
        }
        // Overlapping paths describe a shared edge just once.
        for neighbors in graph.values_mut() {
            neighbors.sort_unstable();
            neighbors.dedup();
        }
        graphs.insert(line.id.as_str(), graph);
    }

    let mut services = BTreeMap::new();
    for service in &service_manifest.services {
        let id = &service.id;
        if id.trim().is_empty() || services.contains_key(id) {
            return Err(ServiceError::InvalidServiceId(id.clone()));
        }
        if service.patterns.is_empty() {
            return Err(ServiceError::EmptyService(id.clone()));
        }
        let identity = service.identity(&topology.options.languages)?;
        let mut patterns = BTreeMap::new();
        for pattern in &service.patterns {
            let key = pattern.id();
            if key.trim().is_empty() || patterns.contains_key(key) {
                return Err(ServiceError::InvalidPatternId {
                    service: id.clone(),
                    pattern: key.into(),
                });
            }
            let resolved =
                resolve_pattern(&graphs, service.line.as_deref(), pattern).map_err(|source| {
                    ServiceError::Pattern {
                        service: id.clone(),
                        pattern: key.into(),
                        source,
                    }
                })?;
            patterns.insert(key.into(), resolved);
        }
        services.insert(id.clone(), ResolvedService { identity, patterns });
    }
    Ok(ServiceNetwork { services })
}

fn resolve_pattern(
    graphs: &HashMap<&str, Graph<'_>>,
    line: Option<&str>,
    pattern: &ServicePattern,
) -> Result<ResolvedPattern, PatternError> {
    let single;
    let (sections, skip) = match (line, pattern) {
        (
            Some(line),
            ServicePattern::SingleLine {
                from,
                via,
                to,
                skip,
                ..
            },
        ) => {
            single = ServiceSection {
                line: line.into(),
                from: from.clone(),
                via: via.clone(),
                to: to.clone(),
            };
            (std::slice::from_ref(&single), skip)
        }
        (None, ServicePattern::Interline { sections, skip, .. }) if !sections.is_empty() => {
            (sections.as_slice(), skip)
        }
        _ => return Err(PatternError::InvalidSections),
    };

    let origin = sections[0].from.as_str();
    let mut end = origin;
    let mut anchors = HashSet::from([origin]);
    let mut boundaries = HashSet::from([origin]);
    let mut legs = Vec::new();
    for section in sections {
        if section.from != end {
            return Err(PatternError::Disconnected {
                end: end.into(),
                start: section.from.clone(),
            });
        }
        let graph = graphs
            .get(section.line.as_str())
            .ok_or_else(|| PatternError::UnknownLine(section.line.clone()))?;
        for station in std::iter::once(&section.from)
            .chain(&section.via)
            .chain([&section.to])
        {
            if !graph.contains_key(station.as_str()) {
                return Err(PatternError::OffLine {
                    station: station.clone(),
                    line: section.line.clone(),
                });
            }
        }
        for target in section.via.iter().chain([&section.to]) {
            if !anchors.insert(target) {
                return Err(PatternError::Repeated(target.clone()));
            }
            legs.push(Leg {
                line: &section.line,
                graph,
                target,
            });
        }
        end = &section.to;
        boundaries.insert(end);
    }
    let (traversal, intervals) = unique_traversal(origin, &legs, &anchors)?;
    let mut skipped = HashSet::new();
    for id in skip {
        if boundaries.contains(id.as_str()) || !traversal.contains(id) || !skipped.insert(id) {
            return Err(PatternError::InvalidSkip(id.clone()));
        }
    }
    let stops = traversal
        .iter()
        .enumerate()
        .filter_map(|(i, id)| (!skipped.contains(id)).then_some(i))
        .collect();
    Ok(ResolvedPattern {
        traversal,
        intervals,
        stops,
    })
}

struct Leg<'a> {
    line: &'a str,
    graph: &'a Graph<'a>,
    target: &'a str,
}

struct Visit<'a> {
    station: &'a str,
    leg: usize,
    neighbors: std::slice::Iter<'a, &'a str>,
}

/// Search complete simple journeys, since a later waypoint can rule out an
/// otherwise valid earlier branch. Stop as soon as two journeys are found.
fn unique_traversal<'a>(
    origin: &'a str,
    legs: &[Leg<'a>],
    anchors: &HashSet<&str>,
) -> Result<(Vec<String>, Vec<String>), PatternError> {
    let mut stack = vec![Visit {
        station: origin,
        leg: 0,
        neighbors: legs[0].graph[origin].iter(),
    }];
    let mut visited = HashSet::from([origin]);
    let mut result = None;
    while let Some(current) = stack.last_mut() {
        let Some(&next) = current.neighbors.next() else {
            visited.remove(current.station);
            stack.pop();
            continue;
        };
        let reached = next == legs[current.leg].target;
        if visited.contains(next) || (!reached && anchors.contains(next)) {
            continue;
        }
        let leg = current.leg + usize::from(reached);
        if leg == legs.len() {
            if result.is_some() {
                return Err(PatternError::Ambiguous);
            }
            let stations = stack
                .iter()
                .map(|step| step.station.to_owned())
                .chain([next.to_owned()])
                .collect();
            let lines = stack
                .iter()
                .map(|step| legs[step.leg].line.to_owned())
                .collect();
            result = Some((stations, lines));
        } else {
            visited.insert(next);
            stack.push(Visit {
                station: next,
                leg,
                neighbors: legs[leg].graph[next].iter(),
            });
        }
    }
    result.ok_or(PatternError::NoTraversal)
}
