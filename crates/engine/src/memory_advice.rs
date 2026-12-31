//! What to do when a solve is refused for memory (fork prototype): the solver says how high its
//! memory setting (`max_factor_entries`) would have to be ([`fieldcraft_solver::Shortfall`]);
//! this adds the two ways on, the memory this computer has and a value to type in.
//!
//! The suggestion stays within half the machine's physical memory for the factor values
//! ([`crate::machine::memory_bound`]), the bound the solve command already enforces; indices and
//! workspace come on top, which the other half leaves room for. Where the memory is unknown (the
//! browser) only the fixed ceiling is named.

use crate::EngineError;
use fieldcraft_solver::{Error as SolverError, Shortfall};

/// Bytes per factor entry (one f64 value).
const ENTRY: u128 = std::mem::size_of::<f64>() as u128;
/// A gigabyte of memory, for the message.
const GIGABYTE: f64 = 1e9; // unit-factors: bytes of memory, not a physical quantity
/// Suggestions are rounded up to whole hundred millions of entries, which reads well in a form.
const ROUND: u128 = 100_000_000;

/// `e` with what to do added, when it is a memory refusal; any other error as it was. `bound` is
/// the session's memory bound (half the physical memory, 0 where unknown), `physical` the
/// machine's memory.
pub(crate) fn advise(e: EngineError, bound: u64, physical: Option<u64>) -> EngineError {
    match e {
        EngineError::Solver(SolverError::Memory(mut s)) => {
            s.advice = advice(&s, bound, physical);
            EngineError::Solver(SolverError::Memory(s))
        }
        EngineError::Context { context, source } => EngineError::Context { context, source: Box::new(advise(*source, bound, physical)) },
        e => e,
    }
}

fn gb(bytes: u128) -> String {
    format!("{:.1} GB", bytes as f64 / GIGABYTE)
}

fn up(entries: u128) -> u128 {
    entries.div_ceil(ROUND).saturating_mul(ROUND)
}

/// The sentences added to the refusal.
fn advice(s: &Shortfall, bound: u64, physical: Option<u64>) -> String {
    let ceiling = crate::cmd::solve::factor_ceiling(bound) as u128;
    // The most entries this computer can safely give the factor values: half its memory.
    // Rounded down to whole hundred millions, a value that reads well and stays within it.
    let safe = (bound > 0).then(|| u128::from(bound) / ENTRY).map(|m| m.min(ceiling)).map(|m| if m >= ROUND { m / ROUND * ROUND } else { m });
    let need =
        if s.at_least { format!("more than {}", gb(s.needed_entries.saturating_mul(ENTRY))) } else { gb(s.needed_entries.saturating_mul(ENTRY)) };
    let mut out = format!(". This step needs {need} for its values (indices and workspace come on top). What to do: ");
    let local = "keep the mesh coarse where the stress does not matter and refine only what you study (a Local Size on its bodies or faces, mesh.size.set, then mesh again)";
    let machine = match (physical, safe) {
        (Some(p), Some(safe)) => format!(
            " This computer has {} of memory; the solver may take half, {}, up to {} entries.",
            gb(u128::from(p)),
            gb(safe.saturating_mul(ENTRY)),
            safe
        ),
        _ => format!(" This computer's memory is unknown here; the setting goes up to {ceiling}."),
    };
    let most = safe.unwrap_or(ceiling);
    if most <= s.limit_entries {
        out.push_str(local);
        out.push_str(": the memory setting is already as high as this computer allows.");
        out.push_str(&machine);
        return out;
    }
    let suggest = if s.at_least {
        // The count stopped at the limit, so the real need is unknown: offer the most that is safe.
        most
    } else if s.needed_entries > most {
        out.push_str(local);
        out.push_str(&format!(
            ": raising the memory setting cannot help, the values alone need more than this computer can give ({}).",
            gb(most.saturating_mul(ENTRY))
        ));
        out.push_str(&machine);
        return out;
    } else {
        up(s.needed_entries).clamp(s.limit_entries.saturating_add(1), most)
    };
    out.push_str(&format!(
        "either {local}, or raise Max factor entries in the Solve form (max_factor_entries) from {} to {suggest} ({} of values){}.",
        s.limit_entries,
        gb(suggest.saturating_mul(ENTRY)),
        if s.at_least { ", the most that is safe here, since the real need is not known yet" } else { "" },
    ));
    out.push_str(&machine);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn short(needed: u128, at_least: bool) -> Shortfall {
        Shortfall { message: "x".into(), needed_entries: needed, at_least, limit_entries: 400_000_000, advice: String::new() }
    }

    const GB32: u64 = 32_000_000_000;

    #[test]
    fn an_exact_need_that_fits_gets_a_rounded_value_and_both_ways() {
        let a = advice(&short(499_960_761, false), GB32 / 2, Some(GB32));
        assert!(a.contains("needs 4.0 GB"), "{a}");
        assert!(a.contains("from 400000000 to 500000000 (4.0 GB of values)"), "{a}");
        assert!(a.contains("Local Size"), "{a}");
        assert!(a.contains("This computer has 32.0 GB of memory; the solver may take half, 16.0 GB, up to 2000000000 entries."), "{a}");
    }

    #[test]
    fn an_unknown_need_gets_the_safe_most() {
        let a = advice(&short(400_100_000, true), GB32 / 2, Some(GB32));
        assert!(a.contains("needs more than 3.2 GB"), "{a}");
        assert!(a.contains("to 2000000000 (16.0 GB of values), the most that is safe here"), "{a}");
    }

    #[test]
    fn a_need_past_the_machine_only_suggests_refining() {
        let a = advice(&short(3_000_000_000, false), 8_000_000_000, Some(16_000_000_000));
        assert!(a.contains("raising the memory setting cannot help"), "{a}");
        assert!(!a.contains("Max factor entries"), "{a}");
    }

    #[test]
    fn a_small_machine_at_its_most_only_suggests_refining() {
        let a = advice(&short(500_000_000, false), 3_200_000_000, Some(6_400_000_000));
        assert!(a.contains("already as high as this computer allows"), "{a}");
    }

    #[test]
    fn an_unknown_machine_names_the_fixed_ceiling() {
        let a = advice(&short(500_000_000, false), 0, None);
        assert!(a.contains("to 500000000"), "{a}");
        assert!(a.contains("memory is unknown here; the setting goes up to 2000000000"), "{a}");
    }

    #[test]
    fn other_errors_pass_unchanged() {
        let e = EngineError::Solver(SolverError::Limit("max_dofs".into()));
        assert_eq!(advise(e.clone(), GB32 / 2, Some(GB32)), e);
    }

    #[test]
    fn a_refused_cantilever_says_what_to_do() {
        let mut s = crate::Session::default();
        s.execute("file.sample", &serde_json::json!({"name": "cantilever"})).unwrap();
        let e = s.execute("solve.static", &serde_json::json!({"step": "Load", "max_factor_entries": 1})).unwrap_err().to_string();
        assert!(e.contains("What to do:") && e.contains("Local Size") && e.contains("max_factor_entries"), "{e}");
    }
}
