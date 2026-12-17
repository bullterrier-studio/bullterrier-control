//! A signal that is its input modulo `period`: the remainder after taking away whole periods, never negative.
//!
//! The output is from 0 up to, and never including, `period`, and a negative input wraps from the top (-0.25 with a
//! period of 1 is 0.75). An integral of a speed wrapped by one cycle is a phase; the output is a position on a circle.

use crate::{Error, Shaper, Signal};

/// Where the input wraps.
#[derive(Clone, Copy, Debug, PartialEq, crate::Params)]
pub struct Params {
    /// The input is taken modulo this, 0.001 to 1000000 (in the input's own unit): the output is from 0 to just under
    /// it. Raising it wraps less often.
    #[param(default = 1.0, unit = Ratio, min = 0.001, max = 1000000.0)]
    pub period: f64,
}

impl Signal {
    /// This signal taken modulo `params.period`: the shaper [`wrap`](super), as [`pipe`](Signal::pipe) of `params`
    /// makes it (checked, named and recorded alike).
    ///
    /// ```
    /// use bullterrier_control::builtin::wrap;
    /// use bullterrier_control::Signal;
    ///
    /// let angle = Signal::constant(-0.25)?;
    /// assert_eq!(angle.wrap(wrap::Params { period: 1.0 })?.sample(&[0.0])?, [0.75]);
    /// assert!(angle.wrap(wrap::Params { period: 0.0 }).is_err());
    /// # Ok::<(), bullterrier_control::Error>(())
    /// ```
    ///
    /// # Errors
    /// As [`Signal::pipe`]: [`Error::Params`] under the name `wrap` listing every rule `params` breaks (a field out of
    /// its range).
    pub fn wrap(&self, params: Params) -> Result<Signal, Error> {
        self.pipe(params)
    }
}

impl Shaper for Params {
    const NAME: &'static str = "wrap";
    type Inputs = ();

    /// `input` modulo `period`, in 0..`period`.
    fn shape(&self, input: &Signal, (): ()) -> Result<Signal, Error> {
        let period = self.period;
        // a tiny negative input rounds up to exactly `period`, which is outside the range: it is the start of the next
        input.mapped(move |value| {
            let wrapped = value.rem_euclid(period);
            if wrapped < period { wrapped } else { 0.0 }
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_core_runs_it_by_name_with_its_parameters_checked() -> Result<(), Error> {
        let angle = Signal::constant(-0.25)?;
        assert_eq!(crate::shape("wrap", &angle, &json!({"period": 1.0}))?.sample(&[0.0])?, [0.75]);
        let refused = crate::shape("wrap", &angle, &json!({"period": 0.0}));
        assert!(matches!(&refused, Err(Error::Params { shaper, .. }) if shaper == "wrap"), "{refused:?}");
        Ok(())
    }
}
