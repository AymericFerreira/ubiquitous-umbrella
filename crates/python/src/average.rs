//! What a shape needs for the Python function `average`.

use std::{sync::mpsc, thread};

use numpy::{PyArray1, PyArrayMethods, PyReadonlyArray1};
use pyo3::{
    exceptions::{PyOSError, PyValueError},
    prelude::*,
};
use ubiquitous_umbrella::{average_many, Average, AverageError, Goal, Part, Region};

/// The numbers of the class `Average` in Python.
pub type Numbers = (f64, f64, usize, bool, f64);

/// The errors, the smallest detail, the most evaluations and the seed.
pub type Wanted = (f64, f64, f64, usize, Option<u64>);

enum Stop {
    /// The function raised an error in Python. It is kept there.
    Raised,
    Refused(AverageError),
}

impl From<AverageError> for Stop {
    fn from(error: AverageError) -> Self {
        Self::Refused(error)
    }
}

/// The function gets an (n, D) array, and must return an array of n numbers.
///
/// It is always called from the thread of the user, because many functions do
/// not work in another one. The rest of the work is done by the other threads.
pub fn average<const D: usize>(
    py: Python<'_>,
    shape: &impl Region<D>,
    function: &Bound<'_, PyAny>,
    surface: bool,
    (relative, absolute, smallest_detail, most_evaluations, seed): Wanted,
) -> PyResult<Numbers> {
    let goal = Goal {
        relative,
        absolute,
        smallest_detail,
        most_evaluations,
        seed: match seed {
            Some(seed) => seed,
            None => getrandom::u64().map_err(|e| PyOSError::new_err(e.to_string()))?,
        },
    };
    let part = if surface {
        Part::Surface
    } else {
        Part::Interior
    };
    let pool = crate::pool::current()?;
    let (ask, questions) = mpsc::channel::<Vec<[f64; D]>>();
    let (reply, replies) = mpsc::channel::<Vec<f64>>();

    thread::scope(|scope| {
        let work = scope.spawn(move || {
            pool.install(move || {
                average_many(shape, part, &goal, |points| {
                    // Without a reply, the function raised an error.
                    let sent = ask.send(points.to_vec());
                    let reply = sent.ok().and_then(|()| replies.recv().ok());
                    reply.ok_or(Stop::Raised)
                })
            })
        });
        let call = || -> PyResult<()> {
            let mut questions = questions;
            loop {
                // This waits without holding the GIL.
                let question;
                (questions, question) = py.detach(move || {
                    let question = questions.recv();
                    (questions, question)
                });
                let Ok(points) = question else {
                    return Ok(());
                };
                let table = PyArray1::from_slice(py, points.as_flattened());
                let values = function.call1((table.reshape([points.len(), D])?,))?;
                let values: PyReadonlyArray1<'_, f64> = values.extract()?;
                // The other side is only gone when it has its own error.
                let _ = reply.send(values.as_slice()?.to_vec());
            }
        };
        let called = call();
        // This ends the wait of the other thread after an error.
        drop(reply);
        let result = py.detach(|| work.join());
        called?;
        match result {
            Ok(Ok(Average {
                value,
                error,
                evaluations,
                reached,
                smallest_detail,
            })) => Ok((value, error, evaluations, reached, smallest_detail)),
            Ok(Err(Stop::Refused(error))) => Err(PyValueError::new_err(error.to_string())),
            Ok(Err(Stop::Raised)) => unreachable!("the error was returned above"),
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}
