//! A signal that rounds its input, taken as 0 to 1, to the nearest of `levels` evenly spaced values from 0 to 1.
//!
//! The levels are k / (`levels` - 1) for k from 0 to `levels` - 1, so 0 and 1 are always among them. An input outside
//! 0 to 1 is clipped to it first, so the output takes only those values. A value halfway between two levels
//! rounds up. A colour ramp read at a posterised position lands exactly on a stop.

use crate::{Error, Shaper, Signal};

/// How many levels the input is rounded to.
#[derive(Clone, Copy, Debug, PartialEq, crate::Params)]
pub struct Params {
    /// How many evenly spaced values from 0 to 1 the output takes, 2 to 1000: 2 gives only 0 and 1, 5 gives 0, 0.25,
    /// 0.5, 0.75 and 1. Raising it makes the steps finer.
    #[param(default = 4, unit = Count, min = 2, max = 1000)]
    pub levels: i64,
}

impl Signal {
    /// This signal, taken as 0 to 1, rounded to `params.levels` levels: the shaper [`posterise`](super), as
    /// [`pipe`](Signal::pipe) of `params` makes it (checked, named and recorded alike).
    ///
    /// ```
    /// use bullterrier_control::builtin::posterise;
    /// use bullterrier_control::Signal;
    ///
    /// let level = Signal::constant(0.6)?;
    /// // five levels: 0, 0.25, 0.5, 0.75, 1; 0.6 is nearest 0.5
    /// assert_eq!(level.posterise(posterise::Params { levels: 5 })?.sample(&[0.0])?, [0.5]);
    /// assert!(level.posterise(posterise::Params { levels: 1 }).is_err());
    /// # Ok::<(), bullterrier_control::Error>(())
    /// ```
    ///
    /// # Errors
    /// As [`Signal::pipe`]: [`Error::Params`] under the name `posterise` listing every rule `params` breaks (a field out
    /// of its range).
    pub fn posterise(&self, params: Params) -> Result<Signal, Error> {
        self.pipe(params)
    }
}

impl Shaper for Params {
    const NAME: &'static str = "posterise";
    type Inputs = ();

    /// `input` clipped to 0..1 and rounded to the nearest k / (`levels` - 1).
    #[expect(clippy::cast_precision_loss, reason = "levels is 2 to 1000")]
    fn shape(&self, input: &Signal, (): ()) -> Result<Signal, Error> {
        let steps = (self.levels - 1) as f64;
        input.mapped(move |value| (value.clamp(0.0, 1.0) * steps).round() / steps)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_core_runs_it_by_name_with_its_parameters_checked() -> Result<(), Error> {
        let level = Signal::constant(0.6)?;
        assert_eq!(crate::shape("posterise", &level, &json!({"levels": 5}))?.sample(&[0.0])?, [0.5]);
        let refused = crate::shape("posterise", &level, &json!({"levels": 1}));
        assert!(matches!(&refused, Err(Error::Params { shaper, .. }) if shaper == "posterise"), "{refused:?}");
        Ok(())
    }
}
