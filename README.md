# MTRD: MeTRo Draw

`mtrd` renders topology graphs, schematic maps and passenger information
displays (PIDS) from metro manifests. YAML is the primary
human-editable format, while JSON uses the same schemas for WebUI interchange.

## Quick Start

### 1. Install the CLI

Install the stable Rust toolchain and run this from the repository root:

```console
cargo install --path crates/mtrd
mtrd --version
```

The remaining examples assume Cargo's binary directory is on `PATH`. If it is
not, invoke the installed binary by its full path or use
`cargo run -q -p mtrd --` in place of `mtrd`.

### 2. Create a topology manifest

Save this small, complete example as `my-map.yaml`:

```yaml
options:
  languages: { set: [en], primary: en }
  lines: { width: 6.0 }
  stations:
    common:
      fill: { diameter: 10.0, color: { type: unified, value: '#FFFFFF' } }
      stroke: { width: 2.0, alignment: outside, color: { type: follow-line } }
    interchange:
      fill: { width: 12.0, color: '#FFFFFF' }
      stroke: { width: 2.0, alignment: outside, color: '#000000' }
stations:
  - id: central
    names:
      en: [Central]
    position: [0.0, 0.0]
  - id: park
    names:
      en: [Park]
    position: [120.0, 0.0]
lines:
  - id: red
    names:
      en: [Red Line]
    color: '#E53935'
    paths:
      - stations: [central, park]
        closed: false
```

Station and line IDs must be unique. A path lists station IDs in travel order,
and `names.en[0]` is the displayed label because `en` is the primary language.
Positions are `[x, y]`, with positive `x` pointing right and positive `y`
pointing down by default.

### 3. Check and render it

Validate the file before rendering it:

```console
mtrd check --topology my-map.yaml
# my-map.yaml: valid

mtrd render --topology --output my-map.svg my-map.yaml
# my-map.svg
```

Open `my-map.svg` in a browser or SVG viewer. After changing station positions,
labels, line colours, or path order, repeat these two commands. Omitting
`--output` writes `my-map.yaml.svg`.

To start from a larger working example instead, ask the CLI to create one:

```console
mtrd example topology > my-map.yaml
```

Use `mtrd example schematic > my-schematic.yaml` when you need an explicitly
laid-out schematic rather than a topology graph. Bundled examples are printed
as YAML. When checking or rendering a saved file, its extension selects YAML or
JSON. Each input to `render --pids` may use either format independently.

## Commands

```console
# Print the installed version. These flag forms are equivalent.
mtrd --version
mtrd -V

# Convert in either direction. File extensions select the formats.
mtrd convert map.yaml map.json
mtrd convert map.json map.yaml

# Print a bundled example manifest. The short aliases shown are equivalent.
mtrd example topology
mtrd example topo
mtrd example t
mtrd example schematic
mtrd example s
mtrd example services
mtrd example pids

# Check topology syntax, schema, and renderability.
mtrd check -t topology.yaml

# Check a schematic manifest's syntax and schema.
mtrd check -s schematic.yaml

# Resolve every pattern in the supplied service catalogue.
mtrd check --services topology.yaml services.yaml

# The long manifest-kind flags and verbosity modes are also supported.
mtrd check --topology -v topology.yaml
mtrd check --schematic -vv schematic.yaml

# Render the topology graph as SVG. These flag forms are equivalent.
mtrd render -to map.svg map.yaml
mtrd render -o map.svg -t map.yaml

# Render a schematic manifest as an SVG schematic map.
mtrd render -s schematic.yaml
mtrd render --schematic -o schematic.svg schematic.json

# Render an on-board passenger information display.
mtrd render --pids topology.yaml services.yaml pids.yaml -o screen.svg

# Without -o or -T, append .svg to the input path.
mtrd render --topology map.yaml

# Use -T to write ./mtrd-<microsecond timestamp>.svg.
mtrd render -tT map.yaml
```

`check` requires exactly one of `-t`/`--topology`, `-s`/`--schematic` and
`--services <TOPOLOGY>`. It
accepts `.yaml`, `.yml`, and `.json` inputs. For a topology manifest, a
successful check means the manifest can be processed by the topology renderer.
It validates that:

- station and line IDs are non-empty and unique;
- distinct stations do not have identical positions;
- every station referenced by a line path exists;
- both coordinates of every station are finite and within the renderer's
  supported numeric range;
- geographic longitudes are within `[-180, 180]` and latitudes are within
  `[-90, 90]` after applying the configured axes;
- an open path contains at least two stations;
- a closed path contains at least three stations; and
- a station occurs at most once in a single path.

Service checks first validate the topology, then resolve every pattern in
the supplied catalogue. An incomplete catalogue is allowed.

These checks concern the manifest itself. Rendering can still fail because of
an output filesystem error, such as an unwritable destination.

For a schematic manifest, a successful check means it satisfies the strict
`SchematicManifest` YAML/JSON schema and every semantic and geometric
invariant required by the renderer. This includes valid IDs and references,
station-port compatibility, complete interchange anchors, octilinear legs,
explicit and feasible corners, exclusive path geometry, finite render bounds,
finite positions, finite positive lengths, and rejection of unknown fields.

With `check -v`, `mtrd` prints the checked manifest as canonical YAML after it passes
validation. With `check -vv`, it prints the detailed Rust debug representation.

## Services and passenger information displays

Three files describe a screen. The [topology](crates/mtrd/examples/topology.yaml)
defines lines, stations and connections. The [service catalogue](crates/mtrd/examples/services.yaml)
defines directed journeys over that network. The [PIDS manifest](crates/mtrd/examples/pids.yaml)
selects the current train state.

### Two lines and five stations

The four `mtrd example` commands describe the same small network. The Red
Line runs from West through Central to Park. At Central, passengers can
change to the Blue Line for North or South.

![Two lines meeting at Central](crates/mtrd/examples/topology.yaml.svg)

Run this from the workspace root to see the eastbound train approaching Central.

```sh
examples=crates/mtrd/examples
cargo run -p mtrd -- render --pids "$examples/topology.yaml" "$examples/services.yaml" "$examples/pids.yaml"
```

![Red Line approaching Central](crates/mtrd/examples/pids.yaml.svg)

### Hong Kong MTR

The [Hong Kong example](crates/mtrd/examples/hk/) shows the East Rail Line
from Lo Wu to Admiralty, approaching Hung Hom with a transfer to the Tuen Ma Line.

```sh
hk=crates/mtrd/examples/hk
cargo run -p mtrd -- render --pids "$hk/topology.yaml" "$hk/services.yaml" "$hk/pids.yaml"
```

![East Rail Line approaching Hung Hom](crates/mtrd/examples/hk/pids.yaml.svg)

The example uses the ten line codes and 98 station codes from MTR's
[Next Train data dictionary, version 1.7](https://opendata.mtr.com.hk/doc/Next_Train_DataDictionary_v1.7.pdf).
Each service uses its line code, such as `EAL`. Pattern IDs such as `LOW-ADM`
are local to this example. The topology uses English and Traditional Chinese
names from the [English](https://www.mtr.com.hk/en/customer/services/system_map.html)
and [Chinese](https://www.mtr.com.hk/ch/customer/services/system_map.html)
MTR maps. Stations with different codes remain distinct, so walking transfers
such as Central to Hong Kong do not appear as same-station interchanges.

The examples run offline. For other networks or updates, MTR publishes
[lines and stations as CSV](https://data.gov.hk/en-data/dataset/mtr-data-routes-fares-barrier-free-facilities/resource/8daba4fe-b879-4a51-8962-27b4cffdc61c).
The [Next Train API](https://data.gov.hk/en-data/dataset/mtr-data2-nexttrain-data)
provides upcoming arrivals. It can distinguish trains via Racecourse (`RAC`)
from the regular Fo Tan branch. It does not supply a complete service
catalogue or map coordinates.

### Berlin U-Bahn

The [Berlin topology](crates/mtrd/examples/berlin/topology.yaml) covers all
26 [U5 stations](https://www.bvg.de/de/verbindungen/linienuebersicht/u5)
and short sections of [U2](https://www.bvg.de/de/verbindungen/linienuebersicht/u2),
[U8](https://www.bvg.de/de/verbindungen/linienuebersicht/u8) and
[U6](https://www.bvg.de/de/verbindungen/linienuebersicht/u6) for transfers.
The [services](crates/mtrd/examples/berlin/services.yaml) include both U5
directions and a short working to Kaulsdorf-Nord. The
[display](crates/mtrd/examples/berlin/pids.yaml) uses German captions
and local station IDs.

```sh
berlin=crates/mtrd/examples/berlin
cargo run -p mtrd -- render --pids "$berlin/topology.yaml" "$berlin/services.yaml" "$berlin/pids.yaml"
```

![U5 approaching Alexanderplatz](crates/mtrd/examples/berlin/pids.yaml.svg)

Both cities use hand-placed Cartesian coordinates, illustrative line colours
and selected operating patterns. Neither example is a live timetable.

### Define a service

A service groups patterns under a passenger-facing identity. IDs are unique
within the catalogue for services and within each service for patterns.
A single-line service inherits the line's name and colour. For example,
the Hong Kong catalogue includes these East Rail patterns.

```yaml
services:
  - id: EAL
    line: EAL
    patterns:
      - {id: LOW-ADM, from: LOW, via: [FOT], to: ADM}
      - {id: ADM-LOW, from: ADM, via: [FOT], to: LOW}
      - {id: ADM-LMC, from: ADM, via: [FOT], to: LMC}
      - {id: ADM-RAC-TAP, from: ADM, via: [RAC], to: TAP}
```

Each pattern follows a unique path from `from` to `to`, passing through any
`via` stations in order. Edges can be travelled in either direction, including
the closing edge of a loop. Supply more waypoints if multiple journeys fit.
A journey must visit each station at most once. To travel on a loop, choose
distinct endpoints and use `via` to select the direction.

Every traversed station is a stop by default. After resolving the journey,
`skip` removes pass-through stations from the display. It cannot remove
the origin, terminus or a section junction. The last stop is the terminus.

### Through services

For a train continuing across lines, replace the service's `line` with a
`title` policy and give each pattern a list of sections. Each section starts
where the previous one ends. Sections also accept `via`. Put any `skip`
list on the pattern. This fictional example uses the
[test network](crates/mtrd/tests/fixtures/topology.yaml) to illustrate a
line change without suggesting that MTR or BVG operates this service.

```yaml
services:
  - id: through
    title: current-line
    patterns:
      - id: east
        sections:
          - {line: green, from: north, to: centre-west}
          - {line: orange, from: centre-west, to: far-east}
```

With `title: current-line`, the screen shows Green Line approaching Centre
West and Orange Line approaching Centre. At the origin it uses the first
outgoing line. To keep a single identity across the same journey, replace
`title: current-line` with the following service-level fields.

```yaml
title: service
names:
  en: [D]
color: "#FF6319"
```

Supply every language in `options.languages.set`. The screen uses the first
name in the primary language for stations, services and lines. Other names
are aliases. The active identity supplies the header and diagram colour.

### Select the display state

```yaml
service: red
pattern: eastbound
next: central
```

`next` must refer to a passenger stop on the selected pattern. The incoming
interval uses chevrons, past intervals use grey and future intervals use
the active colour. The visible window stays fixed near either end.

Interchange badges follow topology line order. At the next station the
renderer excludes both the incoming and outgoing lines of the train.
A station without other lines has no interchange row. This works with a
catalogue containing only the selected service.

By default the CLI appends `.svg` to the PIDS path. Use `-o FILE` or `-T` to
override the destination. Each input accepts YAML or JSON independently.
Library callers can use `resolve_services(&topology, &services)` to inspect
the traversal, line for each interval and stop indices, or
`render_pids_svg(&topology, &services, &pids)` to generate SVG directly.

**Migration from the two-file CLI.** Move each topology line's `routes`
into service patterns. Use the first and last station as endpoints and
supply interior stations as `via` where necessary. Replace PIDS `line` and
`route` with `service` and `pattern`. Remove `labels.line` and put the full
display name in the relevant `names` map. Pass the service file between
the topology and PIDS files.

### Optional display settings

The PIDS manifest accepts these settings, shown with their default values.

```yaml
display:
  width: 1920
  height: 360
  font-family: Noto Sans
  visible-stations: 5
  past-color: "#AAAAAA"
labels:
  terminus: Terminus
  next-station: Next Station
  interchange: Interchange for
```

Use six-digit hex colours for PIDS. The layout scales from a 16:3 canvas,
estimates text widths and relies on fonts installed in the SVG viewer.

## Topology manifest library API

`MetroTopology` supports strict YAML and equivalent JSON serialisation through
`from_yaml`, `to_yaml`, `from_json`, and `to_json`. Its global `options` set
the coordinate system and scale, either an opaque background `color` or
`transparent: true`, the width of line strokes, and the fill and stroke styling
of common and interchange stations.

Topology `background`, `coordinates`, `labels`, and `scale` may all be omitted
on input. Their defaults are an opaque `#FFFFFF` background, Cartesian
coordinates with rightward `x` and downward `y` axes, visible labels
(`hidden: false`), and a scale of `1.0`. Canonical YAML and JSON include these
resolved values.

Generation settings live in a separate YAML generation manifest, not in the
topology manifest.
The optional `density-reshape` block controls pre-layout density analysis.
Its estimator is `vertex-kde` by default; `triangle-quadrature` and
`raster-convolution` are also available. Numeric controls are plain scalar
values in canonical coordinate units (where applicable). Omitted controls use
defaults derived from the source topology:

```yaml
density-reshape:
  estimator: vertex-kde
  method: diffusion
  equalization-strength: 0.5
  bandwidth: 400.0
  mesh-cell-size: 100.0
  raster-pixel-size: 100.0
  padding: 1200.0
  station-weight: 1.0
  segment-weight: 0.01
  density-floor: 0.000001
```

The derived bandwidth is twice the median nearest-neighbour station distance;
for fewer than two stations it uses twice the greater of the line width and
one canonical unit. Mesh cell side defaults to `bandwidth / (2 sqrt(2))`,
raster pixel size to `bandwidth / 4`, and padding to three bandwidths. Station
weight defaults to `1`; each unique physical segment contributes once with
weight per unit length equal to the inverse nearest-neighbour scale. The floor
defaults to 5% of mean source demand over the padded domain. Values must be
finite; lengths and the floor must be positive, weights nonnegative, and at
least one demand weight positive. Mesh and raster resolution cannot be coarser
than their defaults relative to the resolved bandwidth. Analysis size is
limited to 250,000 triangles or one million raster pixels.
The deformation method is `diffusion` by default; `triangle-area` selects the
regularised mesh optimiser. `equalization-strength` must be between `0` and
`1`, inclusive; `0` is an identity warp and the default `0.5` gives partial
equalisation. The British spelling `equalisation-strength` is accepted on input,
while serialisation emits the canonical North American spelling. A warp that
cannot preserve positive triangle areas or a simple boundary fails with a typed
error rather than silently reducing its strength.

`GenerationManifest` is the strict YAML model; omitted fields use defaults. A
[sample generation manifest](crates/mtrd/examples/generation.yaml) is included.
The private `mtrd-devtools derive topology.yaml [generation.yaml]` command
exports the defaults resolved for that topology as numeric scalars. It
writes YAML to stdout when the output path is omitted and also accepts a JSON
output path.
`mtrd check` validates only topology and schematic manifests. Generation
manifest validation belongs under a future `mtrd generate check` command; the
public CLI has no `generate` entrypoint yet. For now, the private developer
command `mtrd-devtools density -m generation.yaml topology.yaml` reads and
validates the generation manifest for that invocation.

`analyze_density(&MetroTopology, &GenerationManifest)` exposes the resolved
parameters, mesh, sampled densities, triangle masses, and diagnostics. The
private `mtrd-devtools density` command provides inspectable data and an
optional SVG heatmap. `analyze_density_warp` computes the continuous pre-layout
deformation, preserving source coordinates. The private command
`mtrd-devtools warp -m generation.yaml topology.yaml --render` writes a
`topology.warp.yaml` analysis and `topology.warp.yaml.svg` showing the deformed
mesh, station markers, and warped source segments. It also accepts a JSON output
path. The later schematic layout stage is not yet available.

The whole `coordinates` mapping may be omitted, and `axes` may be omitted when
`type` is present. If the mapping is present, `type` is required:

```yaml
options:
  coordinates:
    type: cartesian
    axes: r-d
```

The global coordinate scale defaults to `1.0` and may be overridden alongside
the other global options. It multiplies projected station coordinates for both
coordinate systems:

```yaml
options:
  scale: 3.0
```

The scale must be finite and strictly positive. It multiplies coordinate
spacing, line widths, and common/interchange station fill and stroke lengths.
Canonical YAML and JSON always include the resolved scale, including when it
was omitted on input.

Cartesian axes may be `r-d`, `r-u`, `l-d`, `l-u`, `d-r`, `d-l`, `u-r`, or
`u-l`. Each letter gives the positive direction of the corresponding value in
the station's `[x, y]` position. At the default scale, one Cartesian coordinate
unit is one SVG user unit. The corrected default renders positive `y`
downwards; use explicit `axes: r-u` to preserve the orientation produced for
omitted options by older versions.

Geographic positions are longitude and latitude values whose order and signs
are selected in the same way:

```yaml
options:
  coordinates:
    type: geographic
    axes: e-n
```

Geographic axes may be `e-n`, `e-s`, `w-n`, `w-s`, `n-e`, `n-w`, `s-e`, or
`s-w`; `n-e` is the default. For example, Los Angeles is approximately
`[34.0, -118.0]` with `n-e` and `[34.0, 118.0]` with `n-w`.

The renderer finds the direct numeric longitude and latitude bounds, uses their
average as the centre, and applies a local equirectangular projection with the
IUGG mean Earth radius of `6,371,008.8 m`. Longitude is scaled by the cosine of
the centre latitude. The north-west projected boundary becomes `(0, 0)` in the
renderer's right/down coordinate system. Antimeridian wrapping is not applied.
At the default scale, one projected metre is one SVG user unit. Geographic
topology line widths and common/interchange station fill and stroke lengths are
also specified in metres and converted to SVG user units by the global scale.

Canonical YAML and JSON always include `coordinates`, `type`, and the resolved
`axes`, including when defaults were omitted on input.

For shared segments and branches, see the East Rail and Tseung Kwan O lines
in the [Hong Kong topology](crates/mtrd/examples/hk/topology.yaml).

An explicit `transparent: false` may accompany a background colour and
`colour` is accepted on input; canonical output uses `color` and omits the
redundant transparency field. A coloured background is rendered across the
entire SVG viewport, while a transparent background emits no background
rectangle. Stations used by more than one distinct line receive interchange
styling; other stations receive common styling. Common-station fill and stroke
colours support the `unified` and `follow-line` policies. Station stroke
alignment is `inside`, `center`, or `outside`, with `centre` accepted on input.
Station-name labels are displayed when `options.labels.hidden` is `false` and
omitted when it is `true`. The primary language's first name is the main label.
When `options.languages.secondary` is set, its first name appears on a second
line. Both labels are XML-escaped in SVG output.

Both topology and schematic manifests require `options.languages`. Its `set`
lists every language used by every station and line `names` map; each map must
have exactly those keys and a non-empty first name for each language. `primary`
must be in `set`. Optional `secondary` must also be in `set` and differ from
`primary`. For example:

```yaml
languages:
  set: [de-ch, fr-ch, it-ch, rm-ch, en]
  primary: de-ch
  secondary: en
```

The set is stored in sorted order in canonical YAML and JSON.

Configuration keys and enum values use kebab-case in canonical YAML and JSON.
For example, schematic routes use `station-id` and `single-line`, while Rust
fields and variants retain their conventional `snake_case` and `PascalCase`.
Canonical YAML keeps positions and each locale's names in compact flow style:

```yaml
position: [754.0, 323.0]
names:
  de: [München]
  en: [Munich]
```

## Schematic manifest library API

The library also defines the semantic schematic-map schema documented in
[`docs/schematic-map/v4.md`](docs/schematic-map/v4.md). `SchematicManifest`
supports strict YAML and equivalent JSON serialisation through `from_yaml`,
`to_yaml`, `from_json`, and `to_json`. Schematic positions are `[x, y]` arrays,
lengths are finite positive scalars, and unknown fields are rejected.

Global `options` set either an opaque background `color` or
`transparent: true`, declare required `languages`, group line styling under
`lines`, and station styling under `stations.common` and
`stations.interchange`. An explicit
`transparent: false` may accompany the background colour.
Common-station colours support
the tagged `unified` and `follow-line` policies. Station stroke alignment is
`inside`, `center`, or `outside`; `centre` is accepted on input and serialised
canonically as `center`. Likewise, every `color` field in topology and
schematic manifests also accepts `colour` on input and is serialised
canonically as `color`.

`render_schematic_svg` validates, resolves, and renders this schema in the
library. The `mtrd render -s` CLI is a thin file adapter around that API and
uses the same output naming options as topology rendering. It draws line
strokes, rounded explicit corners, circles, and oriented interchange capsules;
labels, legends, titles, and line marks remain deferred.
[`crates/mtrd/examples/schematic.yaml`](crates/mtrd/examples/schematic.yaml) is
a representative semantic manifest.

## Licence

MTRD is licensed under the [GNU Lesser General Public License, version 3
only](LICENSE) (`LGPL-3.0-only`). It incorporates the terms of the
[GNU General Public License, version 3](COPYING).
