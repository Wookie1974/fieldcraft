//! Test data: values measured on the real part, kept with its model so that a solve can be compared
//! with them (the engine's `model.test_data.import` and `results.test_data`).
//!
//! Each value names what was measured (the strain of a grid of a virtual strain gauge, or a results
//! field at a point), the value and, when it is known, its uncertainty, all in SI. Nothing here is
//! read by a solver, so a table is left out of what a step's result depends on
//! ([`Model::step_inputs`]).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{Error, MAX_NAME_LEN, Model, Result, check_coordinates, context, finite, insert_new, remove_existing, require};

/// Most values of one table.
pub const MAX_VALUES: usize = 100_000;
/// Longest label of a value and of a table's source, in characters.
pub const MAX_LABEL_LEN: usize = 200;

/// Where a value was measured, and what it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Measured {
    /// The strain of a gauge of the model; a rosette's grid by its angle (radians).
    Gauge {
        gauge: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        angle: Option<f64>,
    },
    /// A results field, by the engine's id, at a point (m).
    Point { field: String, at: [f64; 3] },
}

/// One measured value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestValue {
    /// What the test calls it: its own among the table's values.
    pub label: String,
    pub measured: Measured,
    pub value: f64,
    /// Its uncertainty, as a difference of the same quantity; `None`: not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncertainty: Option<f64>,
    /// The step it is to be compared with; `None`: the one asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
}

/// A table of measured values.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestData {
    /// The file it was read from, by name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub values: Vec<TestValue>,
}

impl TestData {
    pub fn validate(&self) -> Result<()> {
        if self.values.is_empty() || self.values.len() > MAX_VALUES {
            return Err(Error::Limit(format!("a table holds 1 to {MAX_VALUES} values, got {}", self.values.len())));
        }
        let text = |what: &str, t: &str| {
            if t.trim().is_empty() || t.chars().count() > MAX_LABEL_LEN || t.chars().any(char::is_control) {
                return Err(Error::Invalid(format!("{what} must have 1 to {MAX_LABEL_LEN} printable characters")));
            }
            Ok(())
        };
        self.source.as_deref().map_or(Ok(()), |s| text("the source", s))?;
        let mut labels = BTreeSet::new();
        for v in &self.values {
            text("a value's label", &v.label)?;
            let about = |e| context("value", &v.label, e);
            if !labels.insert(v.label.as_str()) {
                return Err(Error::Invalid(format!("the label `{}` is there twice", crate::short(&v.label))));
            }
            finite("the value", v.value).map_err(about)?;
            if let Some(u) = v.uncertainty
                && !(u > 0.0 && u.is_finite())
            {
                return Err(about(Error::Invalid(format!("the uncertainty must be a positive number, got {u}"))));
            }
            if let Some(step) = &v.step {
                crate::check_name("step", step).map_err(about)?;
            }
            match &v.measured {
                Measured::Gauge { angle, .. } => {
                    angle.map_or(Ok(0.0), |a| finite("the grid's angle", a)).map_err(about)?;
                }
                Measured::Point { field, at } => {
                    if field.is_empty() || field.len() > MAX_NAME_LEN || !field.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                        return Err(about(Error::Invalid("the quantity must be the id of a results field".into())));
                    }
                    check_coordinates(at).map_err(about)?;
                }
            }
        }
        Ok(())
    }
}

impl Model {
    pub fn test_data(&self) -> &BTreeMap<String, TestData> {
        &self.test_data
    }

    /// Add a table; the gauges it names must exist (its steps need not: a table outlives them).
    pub fn add_test_data(&mut self, name: &str, data: TestData) -> Result<()> {
        data.validate().map_err(|e| context("test data", name, e))?;
        for v in &data.values {
            if let Measured::Gauge { gauge, .. } = &v.measured {
                require(&self.strain_gauges, "strain gauge", gauge).map_err(|e| context("test data", name, context("value", &v.label, e)))?;
            }
        }
        insert_new(&mut self.test_data, "test data", name, data)
    }

    pub fn remove_test_data(&mut self, name: &str) -> Result<TestData> {
        remove_existing(&mut self.test_data, "test data", name)
    }

    /// The tables that hold a value of strain gauge `name`.
    pub fn strain_gauge_users(&self, name: &str) -> Vec<String> {
        let names = |d: &TestData| d.values.iter().any(|v| matches!(&v.measured, Measured::Gauge { gauge, .. } if gauge == name));
        self.test_data.iter().filter(|(_, d)| names(d)).map(|(n, _)| format!("test data `{n}`")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rename::Kind;
    use crate::{GeometryRef, Procedure, Set, Step, StrainGauge};

    fn value(label: &str, measured: Measured) -> TestValue {
        TestValue { label: label.into(), measured, value: 5e-4, uncertainty: Some(1e-5), step: Some("Load".into()) }
    }

    fn at(x: f64) -> Measured {
        Measured::Point { field: "displacement_z".into(), at: [x, 0.0, 0.0] }
    }

    #[test]
    fn a_table_follows_gauges_and_steps_and_survives_a_file() {
        let mut m = Model::default();
        m.add_set("top", Set::of_geometry(vec![GeometryRef::face("Arm", "F1:top").unwrap()])).unwrap();
        m.add_step(Step::new("Load", Procedure::Static {}), None).unwrap();
        let g = StrainGauge {
            surface: "top".into(),
            at: [0.0; 3],
            direction: [1.0, 0.0, 0.0],
            axes: None,
            length: 0.003,
            width: 0.001,
            rosette: Vec::new(),
        };
        m.add_strain_gauge("SG3", g).unwrap();
        let gauge = Measured::Gauge { gauge: "SG3".into(), angle: None };
        let table = TestData { source: Some("run 4.csv".into()), values: vec![value("SG 3 / 0°", gauge), value("LVDT 1", at(0.05))] };
        m.add_test_data("Run4", table).unwrap();
        assert!(m.remove_strain_gauge("SG3").unwrap_err().to_string().contains("test data `Run4`"));
        m.rename(Kind::StrainGauge, "SG3", "Root").unwrap();
        m.rename(Kind::Step, "Load", "Lift").unwrap();
        m.rename(Kind::TestData, "Run4", "Run_4").unwrap();
        let t = &m.test_data()["Run_4"];
        assert_eq!(t.values[0].measured, Measured::Gauge { gauge: "Root".into(), angle: None });
        assert!(t.values.iter().all(|v| v.step.as_deref() == Some("Lift")));
        let read: Model = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(read, m);
        m.remove_test_data("Run_4").unwrap();
        m.remove_strain_gauge("Root").unwrap();
        assert!(!serde_json::to_string(&Model::default()).unwrap().contains("test_data"));
    }

    #[test]
    fn bad_tables_are_refused() {
        let mut m = Model::default();
        let ok = value("A", at(0.0));
        for (bad, says) in [
            (vec![], "1 to"),
            (vec![ok.clone(), ok.clone()], "twice"),
            (vec![value(" ", at(0.0))], "printable"),
            (vec![value("A\nB", at(0.0))], "printable"),
            (vec![value("A", at(f64::NAN))], "`A`"),
            (vec![value("A", Measured::Gauge { gauge: "nope".into(), angle: None })], "nope"),
            (vec![value("A", Measured::Point { field: "a b".into(), at: [0.0; 3] })], "field"),
            (vec![TestValue { value: f64::INFINITY, ..ok.clone() }], "value"),
            (vec![TestValue { uncertainty: Some(0.0), ..ok.clone() }], "uncertainty"),
            (vec![TestValue { step: Some("1 bad".into()), ..ok.clone() }], "step"),
        ] {
            let e = m.add_test_data("T", TestData { source: None, values: bad }).unwrap_err().to_string();
            assert!(e.contains(says), "{e}");
        }
        assert!(m.test_data().is_empty());
    }
}
