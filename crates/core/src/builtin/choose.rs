//! A signal that is an option number from 0 to `options` - 1, drawn anew at each event and never the same twice in a
//! row.
//!
//! Before the first matching event the value is 0. At each matching event, in time order, it becomes one of the
//! other options, each equally likely, and stays until the next event. So no two neighbouring values are equal
//! (with one option, always 0), the first event included. Events at the same time are one; their strength and
//! duration change nothing. The k-th draw is the k-th number of the stream of `seed` (`SplitMix64`), so the signal
//! is the same for the same events and seed on every machine, and a read at t depends only on the events up to t.
//! Use it as an index: a palette per bar, a look per hit.

use std::convert::Infallible;

use crate::formats::Event;
use crate::hashing::uniform;
use crate::inputs::matching;
use crate::{Error, Signal, Source};

/// How many options, which events change the choice, and the seed.
#[derive(Clone, Debug, PartialEq, crate::Params)]
pub struct Params {
    /// How many options to choose from, 1 to 1000: the value is a whole number below it. 1 never changes.
    #[param(default = 2, unit = Count, min = 1, max = 1000)]
    pub options: i64,
    /// Only events with this label draw a new option; empty takes every event, unlabelled ones too.
    #[param(default = "")]
    pub label: String,
    /// Which sequence, 0 to 4294967295: the same seed gives the same choices on every machine; another seed gives
    /// other ones.
    #[param(default = 0, unit = Count, min = 0, max = 4294967295)]
    pub seed: i64,
}

impl Source for Params {
    const NAME: &'static str = "choose";
    type Inputs = Vec<Event>;

    /// The option held from each matching event on, 0 before the first.
    ///
    /// ```
    /// use bullterrier_control::builtin::choose;
    /// use bullterrier_control::formats::{Event, EventOptions};
    /// use bullterrier_control::lib;
    ///
    /// let bars = (1..=4)
    ///     .map(|bar| Event::new(f64::from(bar), EventOptions::default()))
    ///     .collect::<Result<Vec<_>, _>>()?;
    /// let palette = lib::choose(&bars, choose::Params { options: 3, ..Default::default() })?;
    /// let held = palette.sample(&[0.5, 1.5, 2.5, 3.5, 4.5])?;
    /// assert_eq!(held[0], 0.0); // before the first bar
    /// assert!(held.windows(2).all(|pair| pair[0] != pair[1])); // never twice in a row
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    /// None: every set of events makes a choice.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "options is 1 to 1000 and seed 0 to 4294967295; a draw is in 0..1, so its scaled floor is in 0..options - 1"
    )]
    fn source(&self, events: Vec<Event>) -> Result<Signal, Error> {
        let mut moments: Vec<f64> = matching(&events, &self.label).iter().map(Event::t).collect();
        moments.sort_by(f64::total_cmp);
        moments.dedup();
        // choices[k] is the option from moment k - 1 on; choices[0] is the one before the first
        let others = (self.options - 1) as f64;
        let mut choices = vec![0.0_f64];
        let mut last = 0_u64;
        for index in 0..moments.len() as u64 {
            // one of the options but `last`, each equally likely: the draw picks among them, skipping `last`
            let pick = (uniform(self.seed as u64, index) * others).floor() as u64;
            last = if pick >= last { pick + 1 } else { pick };
            choices.push(last as f64);
        }
        if self.options == 1 {
            choices.fill(0.0);
        }
        Ok(Signal::from_fn(move |times, out| {
            for (value, time) in out.iter_mut().zip(times) {
                // the moments up to and including the time: a read exactly at an event is already its choice
                *value = choices[moments.partition_point(|moment| moment <= time)];
            }
            Ok::<_, Infallible>(())
        }))
    }
}
