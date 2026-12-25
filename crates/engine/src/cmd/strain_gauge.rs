//! `model.strain_gauge.create|edit|delete`: virtual strain gauges glued to the part, and
//! `results.gauges`: what they read in a solved step ([`crate::gauge`]).

use fieldcraft_model::StrainGauge;
use serde_json::{Value, json};

use super::path::current_result;
use super::results::{Want, step_for};
use crate::gauge::{Placed, Reading, place, read};
use crate::requirement::Requirement;
use crate::results::{Kind, Pick, Quantity, shown, shown_all};
use crate::{CommandKind, CommandSpec, EngineError, Result, Session, StepResult};

pub const CREATE: CommandSpec = CommandSpec {
    id: "model.strain_gauge.create",
    label: "Strain Gauge",
    params: r#"{"name": "SG3", "surface": "arm_top" (a set of solid elements' faces), "at": [42, 10, 8], "direction": [1, 0, 0], "axes"?: "Bore" (the coordinate system `direction` is given in, at that point; default the global axes), "length": 3, "width": 1.5 (the size of the measuring grid along the direction and across it), "rosette"?: [0, 45, 90] (degrees from the direction, counter-clockwise seen from outside; up to 6 grids stacked on the point; default one grid along the direction)} — a virtual strain gauge glued to the part, stored with the model; results.gauges reads it. It sits at the surface point nearest to `at`, its direction turned into the surface, and is placed again on the mesh at every reading, so it follows a new mesh. With a mesh, the reply says where it sits (`point`, `distance` from `at`, `normal`, `direction`) or, in `warnings`, why it cannot"#,
    form: Some(super::forms::STRAIN_GAUGE),
    kind: CommandKind::Model,
    requires: &[Requirement::Set],
    run: |s, p| {
        let (name, g) = parse(p)?;
        s.model.add_strain_gauge(&name, g)?;
        placed_reply(s, &name)
    },
};

pub const EDIT: CommandSpec = CommandSpec {
    id: "model.strain_gauge.edit",
    label: "Edit Strain Gauge",
    params: r#"{"name": "SG3", "surface": …} — replaces a strain gauge (the parameters of model.strain_gauge.create)"#,
    form: Some(super::forms::STRAIN_GAUGE),
    kind: CommandKind::Model,
    requires: &[Requirement::StrainGauge],
    run: |s, p| {
        let (name, g) = parse(p)?;
        s.model.replace_strain_gauge(&name, g)?;
        placed_reply(s, &name)
    },
};

pub const DELETE: CommandSpec = CommandSpec {
    id: "model.strain_gauge.delete",
    label: "Delete Strain Gauge",
    params: r#"{"name": "SG3"} — deletes a strain gauge"#,
    form: Some(super::forms::STRAIN_GAUGE_DELETE),
    kind: CommandKind::Model,
    requires: &[Requirement::StrainGauge],
    run: |s, p| {
        let name = super::name(p)?.to_string();
        s.model.remove_strain_gauge(&name)?;
        Ok(json!({ "name": name }))
    },
};

pub const REPORT: CommandSpec = CommandSpec {
    id: "results.gauges",
    label: "Strain Gauges",
    params: r#"{"step"?: "Load", "names"?: ["SG3"] (default all), "frame"?: 0 (default the final state)} — what the model's strain gauges (model.strain_gauge.create) read in a solved static or explicit step. Each reading is the stretch of the gauge's grid over its length, averaged over its width: the mean strain along its direction over the grid, not the value at a node. It comes from the surface's displacements, so it needs no material and holds with plasticity; in a step with large deformation it is the change of the deformed length. With a temperature it is the total strain, free expansion included (`note`). `gauges` has a row per gauge: `strain` and `microstrain` (of the first grid), a rosette's `grids` (`angle` in degrees, `strain`, `microstrain`) and, with three or more different angles, its `principal` strains (`max`, `min`, and `angle`, from the gauge's direction to the larger one; null when they are equal), and where it sits (`point`, `distance`, `normal`, `direction`). One that cannot be read has `strain` null and a `reason`: its point is beside the surface or farther from it than half its length, its grid hangs over an edge, its direction is along the normal"#,
    form: Some(super::forms::RESULTS_GAUGES),
    kind: CommandKind::Session,
    requires: &[Requirement::Result, Requirement::StrainGauge],
    run: |s, p| report(s, p),
};

fn parse(p: &Value) -> Result<(String, StrainGauge)> {
    let name = super::name(p)?.to_string();
    // A form gives null for a field left empty.
    let fields: Value =
        p.as_object().into_iter().flatten().filter(|(k, v)| *k != "name" && !v.is_null()).map(|(k, v)| (k.clone(), v.clone())).collect();
    let mut g: StrainGauge = serde_json::from_value(fields).map_err(|e| EngineError::Params(format!("strain gauge: {e}")))?;
    // Degrees here, as gauges are marked; radians in the model.
    g.rosette.iter_mut().for_each(|a| *a = a.to_radians());
    Ok((name, g))
}

/// An angle of the model in degrees, to ten decimals: 120° typed, kept in radians, reads 120 again and not
/// 119.99999999999999.
pub(super) fn degrees(radians: f64) -> f64 {
    const DECIMALS: f64 = 1e10; // unit-factors: a rounding, not a conversion
    (radians.to_degrees() * DECIMALS).round() / DECIMALS
}

/// The parameters of `model.strain_gauge.edit` that give `g` as it is: lengths in metres, a
/// rosette's angles in degrees.
pub fn edit_params(name: &str, g: &StrainGauge) -> Value {
    let mut p = json!(g);
    p["name"] = json!(name);
    if !g.rosette.is_empty() {
        p["rosette"] = g.rosette.iter().map(|a| degrees(*a)).collect();
    }
    p
}

fn whereabouts(s: &Session, at: &Placed) -> Value {
    let display = s.units();
    json!({"point": shown_all(Quantity::Length, at.point, display), "distance": shown(Quantity::Length, at.distance, display),
        "normal": at.normal, "direction": at.direction})
}

/// Where a gauge just defined sits. It may be defined before there is a mesh, so one that cannot
/// be placed is a warning.
fn placed_reply(s: &Session, name: &str) -> Result<Value> {
    let mut out = json!({ "name": name });
    if let Some(g) = s.model.strain_gauge(name).filter(|_| !s.model.elements().is_empty()) {
        match place(s, g) {
            Ok(at) => out["placed"] = whereabouts(s, &at),
            Err(e) => out["warnings"] = json!([e.to_string()]),
        }
    }
    Ok(out)
}

/// A strain and the same in µm/m, as gauges are read.
fn strain(v: f64) -> Value {
    json!({"strain": v, "microstrain": v * 1e6}) // unit-factors: a strain has no unit; µm/m is how it is written
}

fn reading(g: &StrainGauge, r: &Reading) -> Value {
    let mut out = strain(r.strains.first().copied().unwrap_or(f64::NAN));
    if !g.rosette.is_empty() {
        out["grids"] = g
            .rosette
            .iter()
            .zip(&r.strains)
            .map(|(angle, e)| {
                let mut grid = strain(*e);
                grid["angle"] = json!(degrees(*angle));
                grid
            })
            .collect();
        out["principal"] = json!(r.principal.map(|p| json!({"max": p.max, "min": p.min, "angle": p.angle.map(degrees)})));
    }
    out
}

fn report(s: &Session, p: &Value) -> Result<Value> {
    let step = step_for(s, p, Want::Mesh("results.gauges"))?;
    let result = current_result(s, &step)?;
    let frame: Option<usize> = super::opt::<Option<usize>>(p, "frame")?.flatten();
    let names: Option<Vec<String>> = super::opt::<Option<Vec<String>>>(p, "names")?.flatten().filter(|n| !n.is_empty());
    let all = s.model.strain_gauges();
    let chosen: Vec<(&String, &StrainGauge)> = match &names {
        None => all.iter().collect(),
        Some(names) => {
            names.iter().map(|n| all.get_key_value(n).ok_or_else(|| EngineError::Params(format!("no strain gauge `{n}`")))).collect::<Result<_>>()?
        }
    };
    // A step without displacements, or without that frame, is one refusal, not one for each gauge.
    crate::results::displacements(&result, Pick { mode: 1, frame })?;
    let mut rows = Vec::new();
    for (name, g) in chosen {
        fieldcraft_model::progress::check()?;
        let mut row = json!({"gauge": name, "strain": null, "microstrain": null});
        let mut add = |v: Value| {
            if let (Some(row), Value::Object(v)) = (row.as_object_mut(), v) {
                row.extend(v);
            }
        };
        match place(s, g).and_then(|at| Ok((read(s, &result, g, &at, Pick { mode: 1, frame })?, at))) {
            Ok((r, at)) => {
                add(reading(g, &r));
                add(whereabouts(s, &at));
            }
            Err(e) => add(json!({"reason": e.to_string()})),
        }
        rows.push(row);
    }
    let mut out = json!({"step": step, "frame": frame, "gauges": rows,
        "units": {"point": s.units().symbol(Quantity::Length), "distance": s.units().symbol(Quantity::Length), "microstrain": "µm/m", "angle": "deg"}});
    if heated(s, &step, &result) {
        out["note"] = json!("the step has temperatures: the readings are total strains, free expansion included");
    }
    Ok(out)
}

/// Whether temperatures strain the part in `step`.
fn heated(s: &Session, step: &str, r: &StepResult) -> bool {
    use fieldcraft_model::Load;
    matches!(r.kind(), Kind::Static(x) if x.temperature.is_some())
        || s.model.step(step).is_some_and(|step| {
            step.loads.iter().filter_map(|n| s.model.loads().get(n)).any(|l| matches!(l, Load::Temperature { .. } | Load::TemperatureField { .. }))
        })
}
