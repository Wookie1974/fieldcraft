//! Virtual strain gauges: where a gauge is glued to the part, which way it points and how large
//! its grid is, stored with the model (the engine's `results.gauge.*` and `results.gauges`).
//!
//! A gauge lies on a surface, a set of element faces, at the surface point nearest to `at`. Its
//! direction is the part of `direction` in the surface, given along the global axes or along those
//! of a named coordinate system at that point. The set is resolved against the mesh of the moment,
//! so a gauge follows a new mesh. Nothing here is read by a solver, so a gauge is left out of what
//! a step's result depends on ([`Model::step_inputs`]).
//!
//! A **rosette** is several grids stacked on one point, each at an angle from the gauge's
//! direction, counter-clockwise seen from outside the part.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Error, Model, Result, check_coordinates, context, finite, insert_new, not_in_use, positive, remove_existing, replace_existing, require};

/// Most grids a rosette has.
pub const MAX_GRIDS: usize = 6;

/// A strain gauge ([module docs](self)); lengths in metres, angles in radians.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StrainGauge {
    /// The set whose element faces are the surface.
    pub surface: String,
    /// The centre of the grid.
    pub at: [f64; 3],
    /// The measuring direction; its part along the surface's normal is dropped.
    pub direction: [f64; 3],
    /// The coordinate system `direction` is given in; `None`: the global axes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axes: Option<String>,
    /// The grid's size along the measuring direction.
    pub length: f64,
    /// The grid's size across it.
    pub width: f64,
    /// The angles of a rosette's grids; empty: one grid along the direction.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rosette: Vec<f64>,
}

impl StrainGauge {
    /// The angles of its grids: the rosette's, or the direction itself.
    pub fn angles(&self) -> &[f64] {
        if self.rosette.is_empty() { &[0.0] } else { &self.rosette }
    }

    pub fn validate(&self) -> Result<()> {
        check_coordinates(&self.at)?;
        if !self.direction.iter().all(|c| c.is_finite()) || self.direction == [0.0; 3] {
            return Err(Error::Invalid("the direction must be a finite, non-zero vector".into()));
        }
        check_coordinates(&[positive("the length", self.length)?, positive("the width", self.width)?, 0.0])?;
        if self.rosette.len() > MAX_GRIDS {
            return Err(Error::Limit(format!("a rosette has at most {MAX_GRIDS} grids")));
        }
        for angle in &self.rosette {
            finite("a rosette angle", *angle)?;
            if angle.abs() > std::f64::consts::TAU {
                return Err(Error::Invalid("a rosette angle is within one turn".into()));
            }
        }
        Ok(())
    }
}

impl Model {
    pub fn strain_gauges(&self) -> &BTreeMap<String, StrainGauge> {
        &self.strain_gauges
    }

    pub fn strain_gauge(&self, name: &str) -> Option<&StrainGauge> {
        self.strain_gauges.get(name)
    }

    fn check_strain_gauge(&self, name: &str, g: &StrainGauge) -> Result<()> {
        g.validate().and_then(|()| require(&self.sets, "set", &g.surface)).map_err(|e| context("strain gauge", name, e))?;
        match &g.axes {
            Some(axes) => require(&self.coordinate_systems, "coordinate system", axes).map_err(|e| context("strain gauge", name, e)),
            None => Ok(()),
        }
    }

    pub fn add_strain_gauge(&mut self, name: &str, g: StrainGauge) -> Result<()> {
        self.check_strain_gauge(name, &g)?;
        insert_new(&mut self.strain_gauges, "strain gauge", name, g)
    }

    pub fn replace_strain_gauge(&mut self, name: &str, g: StrainGauge) -> Result<()> {
        self.check_strain_gauge(name, &g)?;
        replace_existing(&mut self.strain_gauges, "strain gauge", name, g)
    }

    pub fn remove_strain_gauge(&mut self, name: &str) -> Result<()> {
        not_in_use("strain gauge", name, self.strain_gauge_users(name))?;
        remove_existing(&mut self.strain_gauges, "strain gauge", name).map(|_| ())
    }

    /// The definitions that use coordinate system `name`.
    pub fn coordinate_system_users(&self, name: &str) -> Vec<String> {
        self.strain_gauges.iter().filter(|(_, g)| g.axes.as_deref() == Some(name)).map(|(n, _)| format!("strain gauge `{n}`")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rename::Kind;
    use crate::{CoordinateSystem, CoordinateSystemKind, GeometryRef, Set};

    fn gauge() -> StrainGauge {
        StrainGauge {
            surface: "top".into(),
            at: [0.042, 0.01, 0.008],
            direction: [1.0, 0.0, 0.0],
            axes: None,
            length: 0.003,
            width: 0.0015,
            rosette: vec![0.0, std::f64::consts::FRAC_PI_4, std::f64::consts::FRAC_PI_2],
        }
    }

    /// Its set and its coordinate system are held while it uses them and followed when renamed; a
    /// file and a change of units give it back.
    #[test]
    fn a_gauge_follows_what_it_names() {
        let mut m = Model::default();
        m.add_set("top", Set::of_geometry(vec![GeometryRef::face("Arm", "F1:top").unwrap()])).unwrap();
        let system = CoordinateSystem::new(CoordinateSystemKind::Cylindrical, [0.0; 3], [0.0, 0.0, 1.0], None).unwrap();
        m.add_coordinate_system("Bore", system).unwrap();
        m.add_strain_gauge("SG3", StrainGauge { axes: Some("Bore".into()), ..gauge() }).unwrap();
        assert!(m.remove_set("top").unwrap_err().to_string().contains("strain gauge `SG3`"));
        assert!(m.remove_coordinate_system("Bore").unwrap_err().to_string().contains("strain gauge `SG3`"));
        m.rename(Kind::Set, "top", "skin").unwrap();
        m.rename(Kind::CoordinateSystem, "Bore", "Axis").unwrap();
        m.rename(Kind::StrainGauge, "SG3", "Hoop").unwrap();
        let g = m.strain_gauge("Hoop").unwrap();
        assert_eq!((g.surface.as_str(), g.axes.as_deref()), ("skin", Some("Axis")));
        let read: Model = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(read, m);
        let mm = m.converted(&|q, v| Some(if q == crate::units::Quantity::Length { v * 1000.0 } else { v })).unwrap();
        let g = mm.strain_gauge("Hoop").unwrap();
        assert!((g.length - 3.0).abs() < 1e-12 && (g.width - 1.5).abs() < 1e-12 && (g.at[0] - 42.0).abs() < 1e-12);
        m.remove_strain_gauge("Hoop").unwrap();
        m.remove_coordinate_system("Axis").unwrap();
        assert!(!serde_json::to_string(&Model::default()).unwrap().contains("strain_gauges"));
    }

    #[test]
    fn bad_gauges_are_refused() {
        let mut m = Model::default();
        m.add_set("top", Set::of_geometry(vec![GeometryRef::face("Arm", "F1:top").unwrap()])).unwrap();
        for bad in [
            StrainGauge { surface: "nope".into(), ..gauge() },
            StrainGauge { axes: Some("nope".into()), ..gauge() },
            StrainGauge { at: [f64::NAN, 0.0, 0.0], ..gauge() },
            StrainGauge { direction: [0.0; 3], ..gauge() },
            StrainGauge { direction: [f64::INFINITY, 0.0, 0.0], ..gauge() },
            StrainGauge { length: 0.0, ..gauge() },
            StrainGauge { width: -1.0, ..gauge() },
            StrainGauge { length: 1e300, ..gauge() },
            StrainGauge { rosette: vec![0.0; MAX_GRIDS + 1], ..gauge() },
            StrainGauge { rosette: vec![f64::NAN], ..gauge() },
        ] {
            assert!(m.add_strain_gauge("G", bad.clone()).is_err(), "{bad:?}");
        }
        m.add_strain_gauge("G", gauge()).unwrap();
        assert_eq!(StrainGauge { rosette: Vec::new(), ..gauge() }.angles(), [0.0]);
    }
}
