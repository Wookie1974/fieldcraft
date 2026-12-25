//! `model.test_data.import|delete`: values measured on the real part, read from a CSV file and kept
//! with the model, and `results.test_data`: the same places and quantities in a solved step beside
//! them.
//!
//! A measured point is read inside the solid element that holds it, else at the nearest point of the
//! mesh's surface within a tolerance, with the element's own interpolation: sensors sit on the
//! design's surface, which a coarse mesh of a round face cuts short of. The reply says how far away
//! the mesh was. A strain is read as the gauge it names reads it ([`crate::gauge`]).
//!
//! The comparison is numbers only: the difference, and the difference over the measurement's
//! uncertainty where that is known. Whether a model is good enough is not FieldCraft's to say.

use std::collections::BTreeMap;
use std::sync::Arc;

use fieldcraft_fem::contact::{Grid, bounds, closest_point};
use fieldcraft_fem::frame::{Vec3, norm, sub};
use fieldcraft_fem::pierce::{face_basis, pierce};
use fieldcraft_io::csv::{self, DecimalMark, Separator};
use fieldcraft_io::roots::Access;
use fieldcraft_model::units::DisplaySystem;
use fieldcraft_model::{Measured, Model, TestData, TestValue, test_data::MAX_VALUES};
use serde_json::{Value, json};

use super::path::{current_result, path_index};
use super::results::{Want, step_for};
use crate::requirement::Requirement;
use crate::results::{Field, Kind, Pick, Quantity, shown, unit_of};
use crate::{CommandKind, CommandSpec, EngineError, Result, Session, StepResult};

pub const IMPORT: CommandSpec = CommandSpec {
    id: "model.test_data.import",
    label: "Import Test Data",
    params: r#"{"name": "Run4", "path": "run4.csv", "separator"?: "auto" | "," | ";" | "tab", "decimal"?: "auto" | "." | ",", "replace"?: false} — reads a table of values measured on the real part and keeps it with the model; results.test_data compares a solve with it. The CSV has a header row and a row per value, its columns in any order: `name` (what the test calls it, its own in the table), `value`, and either `gauge` (a strain gauge of the model, model.strain_gauge.create; with `angle`, in degrees, for one grid of a rosette) or `x`, `y`, `z` and `quantity` (a results.contour id with a value to compare, such as displacement_z or temperature); optional: `unit` (such as mm, MPa, °C, or µm/m, um/m, mm/m and % for a strain), `uncertainty` (in the value's unit), `step`, and `note` or `comment`, which are not kept. A unit can be in the header instead, as in `x [mm]` or `value [µm/m]`; without one a number is in the display system's (a strain: plain). A file with an unknown column, a repeated name, a unit that does not fit or a bad number is refused whole, with its line"#,
    form: Some(super::forms::TEST_DATA_IMPORT),
    kind: CommandKind::Model,
    requires: &[],
    run: import,
};

pub const DELETE: CommandSpec = CommandSpec {
    id: "model.test_data.delete",
    label: "Delete Test Data",
    params: r#"{"name": "Run4"} — deletes a table of measured values"#,
    form: Some(super::forms::TEST_DATA_DELETE),
    kind: CommandKind::Model,
    requires: &[Requirement::TestData],
    run: |s, p| {
        let name = super::name(p)?.to_string();
        s.model.remove_test_data(&name)?;
        Ok(json!({ "name": name }))
    },
};

pub const COMPARE: CommandSpec = CommandSpec {
    id: "results.test_data",
    label: "Compare with Test",
    params: r#"{"name"?: "Run4" (default the only table), "step"?: "Load" (for the values that name none), "frame"?: 0 (default the final state), "tolerance"?: 1 (how far a point may be from the mesh; default 1 % of the mesh's diagonal)} — a table of measured values (model.test_data.import) beside a solve. `rows` has one row per value: `measured`, `calculated`, `difference` (calculated − measured), `relative` (over |measured|; null for a measured 0), `uncertainty` and `normalised` (difference over uncertainty; null without one), `unit`, `step`, and for a point `distance` (from the mesh; 0 inside it). A value that cannot be compared has `calculated` null and a `reason`: the step is not solved or its result is stale, the quantity is not in it, the point is outside the part, the gauge gives no reading. `summary` has, per quantity, how many were `compared`, the `mean` difference (each value counts once, repeated readings of one gauge too), the `spread` (standard deviation of the differences, from two on), the `largest` difference by size, with its sign and, of those with an uncertainty, how many are `within` it; `not_compared` counts the rest. It compares numbers; it does not say that a model is validated"#,
    form: Some(super::forms::RESULTS_TEST_DATA),
    kind: CommandKind::Session,
    requires: &[Requirement::Result, Requirement::TestData],
    run: compare,
};

/// The columns a table may have.
const COLUMNS: [&str; 13] = ["name", "gauge", "angle", "x", "y", "z", "quantity", "value", "unit", "uncertainty", "step", "note", "comment"];

/// The size of a strain written in `unit`; `None` when it is not a unit of strain. A strain has no
/// dimension, so the unit list has none for it.
fn strain_unit(unit: &str) -> Option<f64> {
    Some(match unit {
        "" | "1" | "m/m" | "mm/mm" => 1.0,
        "µm/m" | "μm/m" | "um/m" | "microstrain" | "µε" | "με" | "ustrain" => 1e-6, // unit-factors: a strain's own notation
        "mm/m" => 1e-3,                                                             // unit-factors: a strain's own notation
        "%" => 1e-2,                                                                // unit-factors: a strain's own notation
        _ => return None,
    })
}

/// The quantity an uncertainty or a difference of `q` is: a step for a temperature.
fn difference_of(q: Quantity) -> Quantity {
    if q == Quantity::Temperature { Quantity::TemperatureDifference } else { q }
}

/// Fields with a value to compare: not a status code.
fn comparable(id: &str) -> Option<Field> {
    Field::parse(id).filter(|f| !matches!(f, Field::ContactStatus | Field::WallHeatFlux))
}

fn si(v: f64, unit: &str, q: Quantity, input: &DisplaySystem) -> std::result::Result<f64, String> {
    let typed = if unit.is_empty() { json!(v) } else { json!({"value": v, "unit": unit}) };
    match crate::units::read(&typed, q, input) {
        Some(Ok(v)) => Ok(v),
        Some(Err(e)) => Err(e.to_string()),
        None => Err(format!("`{unit}` is not a unit")),
    }
}

fn parse(bytes: &[u8], separator: Separator, decimal: DecimalMark, input: &DisplaySystem) -> Result<Vec<TestValue>> {
    let mut table = csv::read_text_table(bytes, separator, decimal, MAX_VALUES)?;
    // `x [mm]`: the column and the unit in its header.
    let mut columns: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for (i, header) in table.columns.iter().enumerate() {
        let (name, unit) = match header.split_once('[').and_then(|(n, u)| Some((n, u.trim_end().strip_suffix(']')?))) {
            Some((n, u)) => (n.trim().to_lowercase(), u.trim().to_string()),
            None => (header.to_lowercase(), String::new()),
        };
        if !COLUMNS.contains(&name.as_str()) {
            return Err(EngineError::Params(format!("line 1: unknown column `{header}` (columns: {})", COLUMNS.join(", "))));
        }
        if columns.insert(name.clone(), (i, unit)).is_some() {
            return Err(EngineError::Params(format!("line 1: column `{name}` is there twice")));
        }
    }
    for wanted in ["name", "value"] {
        if !columns.contains_key(wanted) {
            return Err(EngineError::Params(format!("line 1: there is no column `{wanted}`")));
        }
    }
    let rows = std::mem::take(&mut table.rows);
    let mut out = Vec::with_capacity(rows.len());
    for (line, cells) in &rows {
        let at_line = |why: String| EngineError::Params(format!("line {line}: {why}"));
        let cell = |name: &str| columns.get(name).and_then(|(i, _)| cells.get(*i)).map_or("", String::as_str);
        let header_unit = |name: &str| columns.get(name).map_or("", |(_, u)| u.as_str());
        let mut number = |name: &str| -> Result<Option<f64>> {
            let text = cell(name);
            if text.is_empty() { Ok(None) } else { Ok(Some(table.number(text, *line, name)?)) }
        };
        let label = cell("name").to_string();
        if label.is_empty() {
            return Err(at_line("the value has no name".into()));
        }
        let value = number("value")?.ok_or_else(|| at_line(format!("`{label}` has no value")))?;
        let uncertainty = number("uncertainty")?;
        let unit = if cell("unit").is_empty() { header_unit("value") } else { cell("unit") };
        let position = [number("x")?, number("y")?, number("z")?];
        let angle = number("angle")?;
        let (gauge, quantity) = (cell("gauge"), cell("quantity"));
        let (measured, value, uncertainty) = if gauge.is_empty() {
            let (Some(x), Some(y), Some(z)) = (position[0], position[1], position[2]) else {
                return Err(at_line(format!("`{label}` names no gauge and has no complete position (x, y, z)")));
            };
            if angle.is_some() {
                return Err(at_line(format!("`{label}` has an angle but no gauge")));
            }
            let field = comparable(quantity).ok_or_else(|| {
                at_line(match quantity {
                    "" => format!("`{label}` has no quantity"),
                    "strain" => format!("`{label}` is a strain at a point: name the gauge that reads it"),
                    q => format!("`{q}` is not a quantity to compare (use a results.contour field)"),
                })
            })?;
            let mut at = [x, y, z];
            for (v, name) in at.iter_mut().zip(["x", "y", "z"]) {
                *v = si(*v, header_unit(name), Quantity::Length, input).map_err(at_line)?;
            }
            let convert = |v: f64, q: Option<Quantity>| match q {
                Some(q) => si(v, unit, q, input),
                None if unit.is_empty() || unit == "1" => Ok(v),
                None => Err(format!("{quantity} has no unit, got `{unit}`")),
            };
            let q = field.quantity();
            let uncertainty = uncertainty.map(|u| convert(u, q.map(difference_of))).transpose();
            (Measured::Point { field: field.id().into(), at }, convert(value, q).map_err(at_line)?, uncertainty.map_err(at_line)?)
        } else {
            if position.iter().any(Option::is_some) {
                return Err(at_line(format!("`{label}` has a gauge and a position: a gauge has its own")));
            }
            if !matches!(quantity, "" | "strain") {
                return Err(at_line(format!("`{label}` is of a gauge, which reads strain, not `{quantity}`")));
            }
            let size = strain_unit(unit).ok_or_else(|| at_line(format!("`{unit}` is not a unit of strain (µm/m, um/m, mm/m, % or none)")))?;
            if !matches!(header_unit("angle"), "" | "deg" | "°") {
                return Err(at_line("the angle of a rosette's grid is in degrees".into()));
            }
            (Measured::Gauge { gauge: gauge.into(), angle: angle.map(f64::to_radians) }, value * size, uncertainty.map(|u| u * size))
        };
        let step = Some(cell("step")).filter(|s| !s.is_empty()).map(str::to_string);
        out.push(TestValue { label, measured, value, uncertainty, step });
    }
    Ok(out)
}

fn import(s: &mut Session, p: &Value) -> Result<Value> {
    let name = super::name(p)?.to_string();
    let path = super::file_param(s, p, "path", Access::Read)?;
    let text = |key: &str| super::opt::<Option<String>>(p, key).map(Option::flatten);
    let separator = match text("separator")?.as_deref() {
        None | Some("" | "auto") => Separator::Auto,
        Some(",") => Separator::Comma,
        Some(";") => Separator::Semicolon,
        Some("tab" | "\t") => Separator::Tab,
        Some(_) => return Err(EngineError::invalid("separator", "must be \"auto\", \",\", \";\" or \"tab\"")),
    };
    let decimal = match text("decimal")?.as_deref() {
        None | Some("" | "auto") => DecimalMark::Auto,
        Some(".") => DecimalMark::Dot,
        Some(",") => DecimalMark::Comma,
        Some(_) => return Err(EngineError::invalid("decimal", "must be \"auto\", \".\" or \",\"")),
    };
    let bytes = super::file::read_file(&path, csv::MAX_BYTES)?;
    let values = parse(&bytes, separator, decimal, s.input_units())?;
    let missing: Vec<&str> = values.iter().filter_map(|v| v.step.as_deref()).filter(|n| s.model.step(n).is_none()).collect();
    if let Some(step) = missing.first() {
        return Err(EngineError::Params(format!("the table names step `{step}`, which the model does not have")));
    }
    let source = std::path::Path::new(&path).file_name().map(|f| f.to_string_lossy().chars().take(200).collect::<String>());
    let (count, with) = (values.len(), values.iter().filter(|v| v.uncertainty.is_some()).count());
    let gauges = values.iter().filter(|v| matches!(v.measured, Measured::Gauge { .. })).count();
    if super::opt::<Option<bool>>(p, "replace")?.flatten().unwrap_or(false) && s.model.test_data().contains_key(&name) {
        s.model.remove_test_data(&name)?;
    }
    s.model.add_test_data(&name, TestData { source, values })?;
    Ok(json!({"name": name, "values": count, "gauges": gauges, "points": count - gauges, "with_uncertainty": with}))
}

/// The surface of the mesh, for the points measured on it.
struct Skin {
    faces: Vec<(Vec<u32>, Vec<Vec3>)>,
    grid: Grid,
    tolerance: f64,
}

/// A place on the mesh: nodes with their weights, and how far from it the point was.
type Under = (Vec<(u32, f64)>, f64);

impl Skin {
    /// `tolerance`: how far a point may be from the surface; `None`: 1 % of the mesh's diagonal.
    fn new(m: &Model, tolerance: Option<f64>) -> Skin {
        const DEFAULT_TOLERANCE: f64 = 0.01; // unit-factors: relative to the mesh's diagonal
        const MAX_CELLS: usize = 1 << 20;
        let mut faces = Vec::new();
        for face in m.skin_faces() {
            let Some(labels) = m.face_nodes(face) else { continue };
            let Some(xyz) = labels.iter().map(|l| m.node(*l).map(|n| n.xyz)).collect::<Option<Vec<Vec3>>>() else { continue };
            faces.push((labels, xyz));
        }
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for x in faces.iter().flat_map(|(_, xyz)| xyz) {
            for k in 0..3 {
                (lo[k], hi[k]) = (lo[k].min(x[k]), hi[k].max(x[k]));
            }
        }
        let diagonal = if faces.is_empty() { 0.0 } else { norm(sub(hi, lo)) };
        let tolerance = tolerance.unwrap_or(DEFAULT_TOLERANCE * diagonal);
        let boxes: Vec<_> = faces.iter().map(|(_, xyz)| bounds(xyz, tolerance)).collect();
        Skin { faces, grid: Grid::new(&boxes, MAX_CELLS), tolerance }
    }

    /// The surface point nearest to `p` within the tolerance.
    fn nearest(&self, p: Vec3) -> Option<Under> {
        let mut best: Option<Under> = None;
        for (labels, xyz) in self.grid.candidates(p).iter().filter_map(|i| self.faces.get(usize::try_from(*i).ok()?)) {
            let Some(basis) = face_basis(xyz.len()) else { continue };
            let Some(facet) = xyz.get(..basis.corners()).and_then(|c| closest_point(c, p)) else { continue };
            // From the corner facet to the face itself; beside its edge, the facet's place on it.
            let (point, weights) = match pierce(xyz, p, facet.normal) {
                Some(hit) => (hit.point, hit.weights),
                None => {
                    let shape = basis.eval([facet.xi[0], facet.xi[1], 0.0]);
                    let (mut x, mut w) = ([0.0; 3], [0.0; 8]);
                    for ((node, n), w) in xyz.iter().zip(shape.values()).zip(&mut w) {
                        *w = *n;
                        for k in 0..3 {
                            x[k] += n * node[k];
                        }
                    }
                    (x, w)
                }
            };
            let distance = norm(sub(p, point));
            if distance <= self.tolerance && best.as_ref().is_none_or(|(_, d)| distance < *d) {
                best = Some((labels.iter().copied().zip(weights).collect(), distance));
            }
        }
        best
    }
}

/// What a solved step has where a value was measured, and how far the mesh was.
type Calculated = std::result::Result<(f64, Option<f64>), String>;

/// One step's side of a comparison: its result and what has been read of it.
struct Solved {
    step: String,
    result: Arc<StepResult>,
    fields: BTreeMap<&'static str, std::result::Result<Vec<f64>, String>>,
}

impl Solved {
    fn gauge(&self, s: &Session, name: &str, angle: Option<f64>, pick: Pick) -> Calculated {
        /// Angles of a rosette closer than this are the same grid.
        const SAME_ANGLE: f64 = 1e-6; // unit-factors: radians
        let g = s.model.strain_gauge(name).ok_or_else(|| format!("no strain gauge `{name}`"))?;
        let grid = match angle {
            Some(a) => g
                .angles()
                .iter()
                .position(|b| (a - b).abs() < SAME_ANGLE)
                .ok_or_else(|| format!("strain gauge `{name}` has no grid at that angle"))?,
            None if g.angles().len() == 1 => 0,
            None => return Err(format!("strain gauge `{name}` is a rosette: give the angle of its grid")),
        };
        let at = crate::gauge::place(s, g).map_err(|e| e.to_string())?;
        let r = crate::gauge::read(s, &self.result, g, &at, pick).map_err(|e| e.to_string())?;
        r.strains.get(grid).map(|e| (*e, None)).ok_or_else(|| "the gauge has no such grid".into())
    }

    /// `field` at every node of the result, evaluated once.
    fn field(&mut self, s: &Session, id: &str, pick: Pick) -> std::result::Result<&Vec<f64>, String> {
        let field = comparable(id).ok_or_else(|| format!("`{id}` is not a results field"))?;
        let result = &self.result;
        if result.kind().modes().is_some() || matches!(result.kind(), Kind::Harmonic(_)) {
            return Err("the step gives shapes and oscillations, not values to compare".into());
        }
        let values = self.fields.entry(field.id()).or_insert_with(|| {
            if !crate::results::available_in(&s.model, result).contains(&field) {
                return Err(format!("the step has no {}", field.label().to_lowercase()));
            }
            s.field_values(result, field, pick).map_err(|e| e.to_string())
        });
        values.as_ref().map_err(Clone::clone)
    }
}

fn compare(s: &mut Session, p: &Value) -> Result<Value> {
    let tables = s.model.test_data();
    let name = match super::opt::<Option<String>>(p, "name")?.flatten() {
        Some(n) => n,
        None if tables.len() == 1 => tables.keys().next().cloned().unwrap_or_default(),
        None => return Err(EngineError::Params("the model has several tables of test data: give `name`".into())),
    };
    let table = tables.get(&name).cloned().ok_or_else(|| EngineError::Params(format!("no test data `{name}`")))?;
    let frame: Option<usize> = super::opt::<Option<usize>>(p, "frame")?.flatten();
    let pick = Pick { mode: 1, frame };
    let tolerance: Option<f64> = super::opt::<Option<f64>>(p, "tolerance")?.flatten();
    if tolerance.is_some_and(|t| !(t >= 0.0 && t.is_finite())) {
        return Err(EngineError::invalid("tolerance", "must be a length of at least 0"));
    }
    // The step for the values that name none: only looked for when there are some.
    let common = if table.values.iter().any(|v| v.step.is_none()) { Some(step_for(s, p, Want::Mesh("results.test_data"))?) } else { None };
    let mut solved: BTreeMap<String, std::result::Result<Solved, String>> = BTreeMap::new();
    for step in table.values.iter().filter_map(|v| v.step.clone().or_else(|| common.clone())) {
        if let std::collections::btree_map::Entry::Vacant(slot) = solved.entry(step.clone()) {
            let side = if s.model.step(&step).is_none() {
                Err(format!("step `{step}` is not in the model"))
            } else {
                match s.latest_result(&step) {
                    None => Err(format!("step `{step}` is not solved")),
                    Some(_) => current_result(s, &step)
                        .map(|result| Solved { step: step.clone(), result, fields: BTreeMap::new() })
                        .map_err(|e| e.to_string()),
                }
            };
            slot.insert(side);
        }
    }
    // Where each point is: in the solids of its step's result, else on the surface.
    let skin = Skin::new(&s.model, tolerance);
    let mut rows = Vec::with_capacity(table.values.len());
    let mut kept: BTreeMap<String, Vec<(f64, Option<f64>)>> = BTreeMap::new();
    for (i, v) in table.values.iter().enumerate() {
        if i.is_multiple_of(64) {
            fieldcraft_model::progress::check()?;
        }
        let step = v.step.clone().or_else(|| common.clone()).unwrap_or_default();
        let calculated: Calculated = match solved.get_mut(&step) {
            Some(Ok(side)) => match &v.measured {
                Measured::Gauge { gauge, angle } => side.gauge(s, gauge, *angle, pick),
                Measured::Point { field, at } => {
                    let inside = inside(s, side, *at);
                    let result = side.result.clone();
                    side.field(s, field, pick).and_then(|values| {
                        let (nodes, distance) = inside.or_else(|| skin.nearest(*at)).ok_or_else(|| {
                            let far = shown(Quantity::Length, skin.tolerance, s.units());
                            let unit = s.units().symbol(Quantity::Length);
                            format!("the point is outside the part, more than {} {unit} from its mesh", fieldcraft_model::units::format_number(far))
                        })?;
                        let labels = result.nodes();
                        let value: f64 = nodes
                            .iter()
                            .filter(|(_, w)| *w != 0.0)
                            .map(|(l, w)| w * labels.binary_search(l).ok().and_then(|i| values.get(i)).copied().unwrap_or(f64::NAN))
                            .sum();
                        if value.is_finite() { Ok((value, Some(distance))) } else { Err("the quantity has no value there".into()) }
                    })
                }
            },
            Some(Err(why)) => Err(why.clone()),
            None => Err("no step is solved".into()),
        };
        rows.push(row(v, &step, &calculated, s.units()));
        if let Ok((c, _)) = calculated {
            kept.entry(quantity_name(&v.measured).into()).or_default().push((c - v.value, v.uncertainty));
        }
    }
    let compared: usize = kept.values().map(Vec::len).sum();
    let summary: Value = kept.iter().map(|(q, d)| (q.clone(), summary(q, d, s.units()))).collect();
    Ok(json!({"name": name, "source": table.source, "rows": rows, "summary": summary, "compared": compared,
        "not_compared": table.values.len() - compared, "units": {"distance": s.units().symbol(Quantity::Length)}}))
}

/// The nodes and weights of the solid element of the result that holds `at`.
fn inside(s: &mut Session, side: &Solved, at: [f64; 3]) -> Option<Under> {
    // A mesh without solids, or too large for the index, has the surface only.
    let index = path_index(s, &side.step, &side.result).ok()?;
    index.weights(&s.model, at).ok()?.map(|w| (w, 0.0))
}

fn quantity_name(m: &Measured) -> &str {
    match m {
        Measured::Gauge { .. } => "strain",
        Measured::Point { field, .. } => field,
    }
}

/// The unit of a measured quantity as a reply shows it: µm/m for a strain.
fn show(m: &str, units: &DisplaySystem) -> (impl Fn(f64) -> f64, impl Fn(f64) -> f64, Option<String>) {
    let q = Field::parse(m).and_then(Field::quantity);
    let strain = m == "strain";
    let units = units.clone();
    let of = move |q: Option<Quantity>, v: f64| match q {
        Some(q) => shown(q, v, &units),
        None if strain => v * 1e6, // unit-factors: a strain in µm/m
        None => v,
    };
    let (value, difference) = (of.clone(), of);
    let unit = if strain { Some("µm/m".to_string()) } else { None };
    (move |v| value(q, v), move |v| difference(q.map(difference_of), v), unit)
}

fn row(v: &TestValue, step: &str, calculated: &Calculated, units: &DisplaySystem) -> Value {
    let what = quantity_name(&v.measured);
    let (value, difference, unit) = show(what, units);
    let unit = unit.or_else(|| Field::parse(what).and_then(Field::quantity).and_then(|q| unit_of(q, units)));
    let mut out = json!({"value": v.label, "quantity": what, "step": step, "unit": unit, "measured": value(v.value),
        "uncertainty": v.uncertainty.map(&difference), "calculated": null, "difference": null, "relative": null, "normalised": null});
    match &v.measured {
        Measured::Gauge { gauge, angle } => {
            out["gauge"] = json!(gauge);
            if let Some(a) = angle {
                out["angle"] = json!(super::strain_gauge::degrees(*a));
            }
        }
        Measured::Point { at, .. } => out["at"] = json!(crate::results::shown_all(Quantity::Length, *at, units)),
    }
    match calculated {
        Ok((c, distance)) => {
            let d = c - v.value;
            out["calculated"] = json!(value(*c));
            out["difference"] = json!(difference(d));
            // A ratio of temperatures depends on their unit's zero.
            if v.value != 0.0 && what != Field::Temperature.id() {
                out["relative"] = json!(d / v.value.abs());
            }
            out["normalised"] = json!(v.uncertainty.map(|u| d / u));
            if let Some(d) = distance {
                out["distance"] = json!(shown(Quantity::Length, *d, units));
            }
        }
        Err(why) => out["reason"] = json!(why),
    }
    out
}

/// The differences of one quantity, taken together.
fn summary(what: &str, d: &[(f64, Option<f64>)], units: &DisplaySystem) -> Value {
    let (_, difference, unit) = show(what, units);
    let unit = unit.or_else(|| Field::parse(what).and_then(Field::quantity).and_then(|q| unit_of(difference_of(q), units)));
    // In order of size, so that the rows' order changes nothing, not the last digit either.
    let mut sorted: Vec<f64> = d.iter().map(|(d, _)| *d).collect();
    sorted.sort_by(f64::total_cmp);
    let n = d.len() as f64;
    let mean = sorted.iter().sum::<f64>() / n;
    let spread = (d.len() > 1).then(|| (sorted.iter().map(|d| (d - mean) * (d - mean)).sum::<f64>() / (n - 1.0)).sqrt());
    // Of two of one size the positive one.
    let largest = sorted.iter().fold(0.0f64, |m, d| if d.abs() >= m.abs() { *d } else { m });
    let known: Vec<bool> = d.iter().filter_map(|(d, u)| u.map(|u| d.abs() <= u)).collect();
    json!({"compared": d.len(), "unit": unit, "mean": difference(mean), "spread": spread.map(&difference), "largest": difference(largest),
        "with_uncertainty": known.len(), "within": known.iter().filter(|w| **w).count()})
}

#[cfg(test)]
mod tests;
