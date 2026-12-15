//! Core data models for diagrammatic city metro topology and schematic maps.
//!
//! Topology coordinates may be Cartesian or geographic coordinates.
//! Schematic coordinates follow SVG's rightward x-axis and downward y-axis.
//!
//! YAML is the primary, human-editable manifest format. JSON uses the same
//! schemas and is available for interchange with web applications.

mod generation;
mod languages;
mod manifest_format;
mod pids;
mod schematic;
mod service;
mod topology;

use std::collections::BTreeMap;

pub use generation::{
    DensityEstimator, DensityReshapeOptions, DensityWarpMethod, GenerationManifest,
};
pub use languages::{LanguageError, Languages};
pub use pids::{PidsDisplay, PidsLabels, PidsManifest, PidsRenderError, render_pids_svg};
pub use schematic::{
    OctilinearAxis, SchematicBackgroundOptions, SchematicCommonStationFill,
    SchematicCommonStationOptions, SchematicCommonStationStroke, SchematicCorner,
    SchematicInterchangePort, SchematicInterchangeStationFill, SchematicInterchangeStationOptions,
    SchematicInterchangeStationStroke, SchematicLength, SchematicLine, SchematicLineOptions,
    SchematicManifest, SchematicOptions, SchematicPath, SchematicPoint, SchematicRenderError,
    SchematicRouteVisit, SchematicStation, SchematicStationColor, SchematicStationOptions,
    SchematicStationPort, SchematicStationSymbol, SchematicStrokeAlignment, SchematicValueError,
    render_schematic_svg, validate_schematic,
};
pub use service::{
    PatternError, ResolvedPattern, ResolvedService, Service, ServiceError, ServiceIdentity,
    ServiceManifest, ServiceNetwork, ServicePattern, ServiceSection, ServiceTitle,
    resolve_services,
};
pub use topology::{
    ContractedEdge, ContractedNode, ContractedPath, ContractedTopology, DensityAnalysis,
    DensityError, DensityTriangle, DensityWarpAnalysis, DensityWarpDiagnostics,
    DuplicateStationPositionGroup, DuplicateStationPositionGroups, EdgeEndpoint, IncidentEdge,
    LocatedOccurrence, MetroTopology, ReducedTraversal, ResolvedDensityOptions, RetentionReason,
    SchematicGenerationError, SourceSegmentSpan, StationNeighborOrder, TopologyBackgroundOptions,
    TopologyCartesianAxes, TopologyCommonStationFill, TopologyCommonStationOptions,
    TopologyCommonStationStroke, TopologyContractError, TopologyCoordinateOptions,
    TopologyGeographicAxes, TopologyInterchangeStationFill, TopologyInterchangeStationOptions,
    TopologyInterchangeStationStroke, TopologyLabelOptions, TopologyLength, TopologyLine,
    TopologyLineOptions, TopologyOptions, TopologyPath, TopologyPosition, TopologyRenderError,
    TopologyScale, TopologyStation, TopologyStationColor, TopologyStationOptions,
    TopologyStrokeAlignment, TopologyValueError, UnsupportedIntersectionKind, VirtualContinuation,
    WarpedSegment, WarpedStation, analyze_density, analyze_density_warp, contract_topology,
    generate_schematic, render_topology_svg, validate_topology,
};

/// Names indexed by a language such as `en` or `zh-CN`.
///
/// Each manifest's `options.languages.set` determines the required keys. The
/// first entry for a language is its canonical name; following entries are aliases.
pub type LocalizedNames = BTreeMap<String, Vec<String>>;
