//! Support presets (fork prototype): Pinned and Roller, written as the Displacement support they
//! are, each reply saying exactly what it holds.
//!
//! - **Pinned** holds the X, Y and Z movement and leaves every rotation free; "Hold twist" also
//!   holds the rotation about one global axis (a straight beam needs it at one support, or it can
//!   spin about its own axis: `model.check` says so).
//! - **Roller** is free to move along the direction it rolls in, which the user chooses (never
//!   guessed), and holds the other two movements; rotations free, twist as for Pinned.
//!
//! On nodes with no rotations (solids, and plane or axisymmetric elements) holding the movement
//! of a face or an edge also stops it turning: a "pin" there is a clamp. Both presets are refused
//! on such a target, saying so and naming what models a pin on a solid (a Cylindrical support on
//! the hole) or a sliding face (a Frictionless support).

use serde_json::{Value, json};

use crate::{EngineError, Result, Session};

/// The axes the forms name.
const AXES: [&str; 3] = ["X", "Y", "Z"];

/// `p` with a Pinned or Roller preset written as the Displacement support it is, and what it
/// holds in words; any other parameters as they are, with no words.
pub fn expand(s: &Session, p: &Value) -> Result<(Value, Option<String>)> {
    let kind = p.get("type").and_then(Value::as_str);
    if !matches!(kind, Some("pinned" | "roller")) {
        return Ok((p.clone(), None));
    }
    let axis = |key: &str| -> Result<Option<usize>> {
        match p.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(a)) if a.is_empty() => Ok(None),
            Some(Value::String(a)) => match a.as_str() {
                "x" => Ok(Some(0)),
                "y" => Ok(Some(1)),
                "z" => Ok(Some(2)),
                _ => Err(EngineError::invalid(key, "must be x, y or z")),
            },
            Some(_) => Err(EngineError::invalid(key, "must be x, y or z")),
        }
    };
    let twist = axis("twist")?;
    let mut values: [Value; 6] = std::array::from_fn(|_| Value::Null);
    let moves = match kind {
        Some("roller") => {
            let along =
                axis("rolls_along")?.ok_or_else(|| EngineError::invalid("rolls_along", "a roller needs the direction it rolls in: x, y or z"))?;
            for k in (0..3).filter(|&k| k != along) {
                values[k] = json!(0);
            }
            let held: Vec<&str> = (0..3).filter(|&k| k != along).filter_map(|k| AXES.get(k).copied()).collect();
            format!("Roller: holds the {} movement, free along {}", held.join(" and "), AXES.get(along).copied().unwrap_or("X"))
        }
        _ => {
            for v in values.iter_mut().take(3) {
                *v = json!(0);
            }
            "Pinned: holds the X, Y and Z movement".to_string()
        }
    };
    let rotations = match twist {
        Some(k) => {
            if let Some(v) = values.get_mut(3 + k) {
                *v = json!(0);
            }
            let free: Vec<&str> = (0..3).filter(|&j| j != k).filter_map(|j| AXES.get(j).copied()).collect();
            format!("holds the turn about {}; turns about {} free", AXES.get(k).copied().unwrap_or("X"), free.join(" and "))
        }
        None => "every rotation free".to_string(),
    };
    refuse_without_rotations(s, p)?;
    let mut out = p.clone();
    if let Some(o) = out.as_object_mut() {
        o.insert("type".into(), json!("displacement"));
        o.insert("values".into(), Value::Array(values.to_vec()));
        o.remove("twist");
        o.remove("rolls_along");
    }
    Ok((out, Some(format!("{moves}; {rotations}"))))
}

/// What a support form's choice holds, in words, for the form to show as it is filled in: a
/// preset's, Fixed's, or why it is refused; `None` for other kinds.
pub fn describe(s: &Session, p: &Value) -> Option<std::result::Result<String, String>> {
    match p.get("type").and_then(Value::as_str) {
        Some("fixed") => Some(Ok("Fixed: holds every movement and every rotation (on solids, every movement)".into())),
        Some("pinned" | "roller") => Some(match expand(s, p) {
            Ok((_, Some(h))) => Ok(h),
            Ok((_, None)) => Err("not a preset".into()),
            Err(e) => Err(e.to_string()),
        }),
        _ => None,
    }
}

/// Refuse a preset on a set whose nodes have no rotations and lie on solids or plane elements
/// only: there holding a face's or an edge's movement also stops it turning, so a "pin" is a
/// clamp. Nodes of trusses and beams (a truss node held in its three movements is a pin) and of
/// shells pass, and so do nodes on nothing yet (a set of CAD faces before meshing: the model check
/// says it again once there is a mesh, see [`clamping`]).
fn refuse_without_rotations(s: &Session, p: &Value) -> Result<()> {
    let Some(set) = p.pointer("/target/set").and_then(Value::as_str) else { return Ok(()) };
    match clamping(s, set) {
        Some(why) => Err(EngineError::invalid("type", why)),
        None => Ok(()),
    }
}

/// Why a pin or roller on `set` would clamp, or `None` (see [`refuse_without_rotations`]).
pub fn clamping(s: &Session, set: &str) -> Option<String> {
    let r = s.model.resolve_set_partial(set)?;
    if r.nodes.is_empty() {
        // Not meshed yet: faces, edges or points of solid design bodies will be on solid elements.
        let refs = &s.model.sets().get(set)?.geometry;
        let design = s.design.as_deref()?;
        let solid = |name: &str| design.bodies.iter().find(|b| b.name == name).is_some_and(super::hex::has_volume);
        if refs.is_empty() || !refs.iter().all(|g| solid(&g.body)) {
            return None;
        }
        return Some(clamp_words(set));
    }
    let target: std::collections::BTreeSet<u32> = r.nodes.iter().copied().collect();
    let rotating = s.model.rotating_nodes();
    let mut on_continuum = false;
    for e in s.model.elements().values() {
        if !e.nodes.iter().any(|n| target.contains(n)) {
            continue;
        }
        match e.kind.dimension() {
            // A truss's or a beam's node: holding its movements is a pin.
            1 => return None,
            _ => on_continuum = true,
        }
    }
    if !on_continuum || target.iter().any(|n| rotating.contains(n)) {
        return None;
    }
    Some(clamp_words(set))
}

fn clamp_words(set: &str) -> String {
    format!(
        "set `{set}` is on solid (or plane) elements, whose nodes have no rotations: holding the movement of a face or an edge there also stops it turning, so a pin or a roller would act as a clamp. For a pin through a hole use a Cylindrical support on the hole's faces; for a face that slides use a Frictionless support"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session_with_beam() -> Session {
        let mut s = Session::default();
        s.execute("mesh.member.line", &json!({"points": [[0, 0, 0], [3, 0, 0], [6, 0, 0]], "divisions": 4, "kind": "beam2", "name": "L"})).unwrap();
        s
    }

    /// Each preset writes the displacement it stands for and says what it holds.
    #[test]
    fn presets_hold_what_they_say() {
        let mut s = session_with_beam();
        let r =
            s.execute("model.boundary_condition.create", &json!({"name": "pin", "type": "pinned", "target": {"set": "L-p1"}, "twist": "x"})).unwrap();
        assert_eq!(r["holds"], json!("Pinned: holds the X, Y and Z movement; holds the turn about X; turns about Y and Z free"));
        let bc = &s.model.boundary_conditions()["pin"];
        assert!(
            matches!(bc, fieldcraft_model::BoundaryCondition::Displacement { values: [Some(0.0), Some(0.0), Some(0.0), Some(0.0), None, None], .. }),
            "{bc:?}"
        );
        let r = s
            .execute("model.boundary_condition.create", &json!({"name": "roll", "type": "roller", "target": {"set": "L-p3"}, "rolls_along": "x"}))
            .unwrap();
        assert_eq!(r["holds"], json!("Roller: holds the Y and Z movement, free along X; every rotation free"));
        let bc = &s.model.boundary_conditions()["roll"];
        assert!(
            matches!(bc, fieldcraft_model::BoundaryCondition::Displacement { values: [None, Some(0.0), Some(0.0), None, None, None], .. }),
            "{bc:?}"
        );
        // A roller along Z with its twist held about Y.
        s.execute(
            "model.boundary_condition.create",
            &json!({"name": "rz", "type": "roller", "target": {"set": "L-p2"}, "rolls_along": "z", "twist": "y"}),
        )
        .unwrap();
        let bc = &s.model.boundary_conditions()["rz"];
        assert!(
            matches!(bc, fieldcraft_model::BoundaryCondition::Displacement { values: [Some(0.0), Some(0.0), None, None, Some(0.0), None], .. }),
            "{bc:?}"
        );
        s.execute("model.boundary_condition.delete", &json!({"name": "rz"})).unwrap();
        // The direction a roller rolls in is chosen, never guessed.
        let e = s.execute("model.boundary_condition.create", &json!({"name": "r2", "type": "roller", "target": {"set": "L-p2"}})).unwrap_err();
        assert!(e.to_string().contains("direction it rolls in"), "{e}");
        assert!(
            s.execute("model.boundary_condition.create", &json!({"name": "r3", "type": "roller", "target": {"set": "L-p2"}, "rolls_along": "w"}))
                .is_err()
        );
    }

    /// Pinned and Roller on a straight beam with no twist held: model.check says before the solve
    /// that it can spin about its axis; holding the twist at the pin clears it.
    #[test]
    fn a_beam_free_to_spin_is_named_before_the_solve() {
        let spin = |twist: Value| {
            let mut s = session_with_beam();
            s.execute("model.material.create", &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 2.1e11, "poisson": 0.3}})).unwrap();
            s.execute(
                "model.section.create",
                &json!({"name": "S", "set": "L", "material": "Steel", "kind": {"type": "beam", "profile": {"type": "rectangle", "width": 0.1, "height": 0.2}, "orientation": [0, 1, 0]}}),
            )
            .unwrap();
            s.execute("model.boundary_condition.create", &json!({"name": "pin", "type": "pinned", "target": {"set": "L-p1"}, "twist": twist}))
                .unwrap();
            s.execute("model.boundary_condition.create", &json!({"name": "roll", "type": "roller", "target": {"set": "L-p3"}, "rolls_along": "x"}))
                .unwrap();
            s.execute("model.load.create", &json!({"name": "P", "type": "force", "target": {"set": "L-p2"}, "vector": [0, 0, -1000]})).unwrap();
            s.execute(
                "model.step.create",
                &json!({"name": "S1", "procedure": {"type": "static"}, "boundary_conditions": ["pin", "roll"], "loads": ["P"]}),
            )
            .unwrap();
            let r = s.execute("model.check", &json!({})).unwrap();
            let spins =
                r["diagnostics"].as_array().unwrap().iter().any(|d| d["message"].as_str().is_some_and(|m| m.contains("spin about its own axis")));
            (spins, s)
        };
        let (spins, mut s) = spin(Value::Null);
        assert!(spins, "a pin and a roller leave the twist free");
        // The solve, if run anyway, names the cause beside the solver's singular stiffness.
        let e = s.execute("solve.run", &json!({})).unwrap_err().to_string();
        assert!(e.contains("singular") && e.contains("a likely cause: the straight beam of elements"), "{e}");
        let (spins, mut s) = spin(json!("x"));
        assert!(!spins, "the twist is held at the pin");
        s.execute("solve.run", &json!({})).unwrap();
    }

    /// A portal frame drawn as one Beam Line through four points (the knees shared, no
    /// duplicate node) on two pinned bases, pushed sideways at both knees (H/2 each: an
    /// antisymmetric load, so each column carries H/2 and the frame is statically determinate).
    /// The sway is the unit-load (virtual work) result with bending, shear and axial flexibility:
    /// Δ = H h²/12 (L/(E I_b) + 2h/(E I_c)) + H h/(2 G A_s,c) + H h²/(L G A_s,b) + 2 H h³/(L² E A_c)
    /// (S. Timoshenko, D. H. Young, *Theory of Structures*, 2nd ed., McGraw-Hill 1965, ch. 9; the
    /// shear areas are the section's, Cowper's for a rectangle). The Timoshenko element's nodal
    /// displacements are exact for end loads, so the sway agrees to round-off. Without a held
    /// twist, model.check names the frame's turn about the line through its pins first.
    #[test]
    fn a_portal_frame_on_two_pins_sways_as_virtual_work_says() {
        let (h, l, w, d, e, nu, force): (f64, f64, f64, f64, f64, f64, f64) = (4.0, 6.0, 0.1, 0.2, 2.1e11, 0.3, 10_000.0);
        let build = |twist: Value| {
            let mut s = Session::default();
            // Every number here in SI.
            s.execute("model.units", &json!({"system": "m-kg-s-N-Pa"})).unwrap();
            let r = s
                .execute(
                    "mesh.member.line",
                    &json!({"points": [[0, 0, 0], [0, 0, h], [l, 0, h], [l, 0, 0]], "divisions": 8, "kind": "beam2", "height": "in_plane", "name": "Frame"}),
                )
                .unwrap();
            // Three spans of eight: 24 elements and 25 nodes, the knees shared.
            assert_eq!((s.model.elements().len(), s.model.nodes().len()), (24, 25), "{r}");
            let dup = s.execute("mesh.check.duplicates", &json!({})).unwrap();
            assert_eq!(dup.pointer("/counts/coincident").and_then(Value::as_u64).unwrap_or(0), 0, "{dup}");
            s.execute("model.material.create", &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": e, "poisson": nu}})).unwrap();
            s.execute(
                "model.section.create",
                &json!({"name": "S", "set": "Frame", "material": "Steel", "kind": {"type": "beam", "profile": {"type": "rectangle", "width": w, "height": d}, "orientation": [0, 0, 1]}}),
            )
            .unwrap();
            s.execute("model.boundary_condition.create", &json!({"name": "A", "type": "pinned", "target": {"set": "Frame-p1"}, "twist": twist}))
                .unwrap();
            s.execute("model.boundary_condition.create", &json!({"name": "B", "type": "pinned", "target": {"set": "Frame-p4"}})).unwrap();
            for (name, set) in [("P2", "Frame-p2"), ("P3", "Frame-p3")] {
                s.execute("model.load.create", &json!({"name": name, "type": "force", "target": {"set": set}, "vector": [force / 2.0, 0, 0]}))
                    .unwrap();
            }
            s.execute(
                "model.step.create",
                &json!({"name": "Sway", "procedure": {"type": "static"}, "boundary_conditions": ["A", "B"], "loads": ["P2", "P3"]}),
            )
            .unwrap();
            s
        };
        let mut s = build(Value::Null);
        let r = s.execute("model.check", &json!({})).unwrap();
        assert!(
            r["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["message"].as_str().is_some_and(|m| m.contains("turn about the line through its supports, along X"))),
            "{r}"
        );

        let mut s = build(json!("x"));
        let r = s.execute("model.check", &json!({})).unwrap();
        assert!(!r["diagnostics"].as_array().unwrap().iter().any(|d| d["message"].as_str().is_some_and(|m| m.contains("turn about"))), "{r}");
        s.execute("solve.run", &json!({})).unwrap();
        let Some(crate::StepResult::Implicit(fieldcraft_solver::StepResult::Static(st))) = s.result("Sway").map(|r| r.as_ref().clone()) else {
            panic!("static")
        };
        let (g, a) = (e / (2.0 * (1.0 + nu)), w * d);
        let (i, k) = (w * d.powi(3) / 12.0, 10.0 * (1.0 + nu) / (12.0 + 11.0 * nu));
        let exact = force * h * h / 12.0 * (l / (e * i) + 2.0 * h / (e * i))
            + force * h / (2.0 * g * k * a)
            + force * h * h / (l * g * k * a)
            + 2.0 * force * h.powi(3) / (l * l * e * a);
        let knees = [s.model.sets()["Frame-p2"].nodes[0], s.model.sets()["Frame-p3"].nodes[0]];
        for n in knees {
            let at = st.nodes.binary_search(&n).unwrap();
            let ux = st.displacement[at][0];
            assert!((ux - exact).abs() < 1e-6 * exact, "knee {n}: {ux} vs {exact}");
        }
    }

    /// A truss node held in its three movements is a pin: Pinned and Roller are taken on a rod line.
    #[test]
    fn presets_on_trusses_are_pins() {
        let mut s = Session::default();
        s.execute("mesh.member.line", &json!({"points": [[0, 0, 0], [3, 0, 0]], "divisions": 2, "kind": "rod2", "name": "T"})).unwrap();
        s.execute("model.boundary_condition.create", &json!({"name": "pin", "type": "pinned", "target": {"set": "T-p1"}})).unwrap();
        s.execute("model.boundary_condition.create", &json!({"name": "roll", "type": "roller", "target": {"set": "T-p2"}, "rolls_along": "x"}))
            .unwrap();
    }

    /// On solid elements a pin would clamp: refused, naming what to use.
    #[test]
    fn presets_on_solids_are_refused() {
        let mut s = Session::default();
        for (l, xyz) in [(1, [0., 0., 0.]), (2, [1., 0., 0.]), (3, [0., 1., 0.]), (4, [0., 0., 1.])] {
            s.model.set_node(l, xyz).unwrap();
        }
        s.model.set_element(1, fieldcraft_model::ElementKind::Tet4, vec![1, 2, 3, 4]).unwrap();
        s.execute("model.set.create", &json!({"name": "base", "nodes": [1, 2, 3]})).unwrap();
        let e = s.execute("model.boundary_condition.create", &json!({"name": "pin", "type": "pinned", "target": {"set": "base"}})).unwrap_err();
        assert!(e.to_string().contains("act as a clamp") && e.to_string().contains("Cylindrical support"), "{e}");
        assert!(s.model.boundary_conditions().is_empty());
    }
}

#[cfg(test)]
mod single_step_tests {
    use serde_json::json;

    /// A pin and a roller with no twist held: solve.static (the step's own solve, not only
    /// solve.run) names the beam's spin beside the solver's singular stiffness.
    #[test]
    fn a_single_step_solve_names_the_spin_too() {
        let mut s = crate::Session::default();
        s.execute("mesh.member.line", &json!({"points": [[0, 0, 0], [3, 0, 0], [6, 0, 0]], "divisions": 4, "kind": "beam2", "name": "L"})).unwrap();
        s.execute("model.material.create", &json!({"name": "Steel", "elastic": {"type": "isotropic", "young": 2.1e11, "poisson": 0.3}})).unwrap();
        s.execute(
            "model.section.create",
            &json!({"name": "S", "set": "L", "material": "Steel", "kind": {"type": "beam", "profile": {"type": "rectangle", "width": 0.1, "height": 0.2}, "orientation": [0, 1, 0]}}),
        )
        .unwrap();
        s.execute("model.boundary_condition.create", &json!({"name": "pin", "type": "pinned", "target": {"set": "L-p1"}})).unwrap();
        s.execute("model.boundary_condition.create", &json!({"name": "roll", "type": "roller", "target": {"set": "L-p3"}, "rolls_along": "x"}))
            .unwrap();
        s.execute("model.load.create", &json!({"name": "P", "type": "force", "target": {"set": "L-p2"}, "vector": [0, 0, -1000]})).unwrap();
        s.execute(
            "model.step.create",
            &json!({"name": "S1", "procedure": {"type": "static"}, "boundary_conditions": ["pin", "roll"], "loads": ["P"]}),
        )
        .unwrap();
        for p in [json!({"step": "S1"}), json!({})] {
            let e = s.execute("solve.static", &p).unwrap_err().to_string();
            assert!(e.contains("singular") && e.contains("a likely cause: the straight beam of elements"), "{p}: {e}");
        }
    }
}
