use crate::Error;

/// A sample of the results of a stochastic simulation: one value per replicate, simulation
/// time and variable.
///
/// The values are stored by cell (a time and a variable), each cell the values of its
/// replicates in their order, so the ECF of a cell reads one slice and a sample grows by
/// replicates without moving its values.
#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    variables: Vec<String>,
    times: Vec<f64>,
    /// The cell of the time `t` and the variable `v` is `cells[t * variables + v]`.
    cells: Vec<Vec<f64>>,
}

impl Sample {
    /// An empty sample of the variables and the simulation times.
    ///
    /// # Errors
    ///
    /// Without variables or times, with a repeated variable or a time which is not finite.
    pub fn new(variables: Vec<String>, times: Vec<f64>) -> Result<Self, Error> {
        if variables.is_empty() || times.is_empty() {
            return Err(Error::invalid("a sample needs a variable and a time"));
        }
        for (i, name) in variables.iter().enumerate() {
            if variables[..i].contains(name) {
                return Err(Error::invalid(format!("the variable {name} is repeated")));
            }
        }
        if let Some(t) = times.iter().find(|t| !t.is_finite()) {
            return Err(Error::invalid(format!(
                "the simulation time {t} is not finite"
            )));
        }
        let cells = vec![Vec::new(); variables.len() * times.len()];
        Ok(Self {
            variables,
            times,
            cells,
        })
    }

    /// The names of the variables.
    #[must_use]
    pub fn variables(&self) -> &[String] {
        &self.variables
    }

    /// The simulation times.
    #[must_use]
    pub fn times(&self) -> &[f64] {
        &self.times
    }

    /// The number of replicates.
    #[must_use]
    pub fn size(&self) -> usize {
        self.cells[0].len()
    }

    /// The number of cells: the times by the variables.
    #[must_use]
    pub fn n_cells(&self) -> usize {
        self.cells.len()
    }

    /// The values of the replicates of the time `time` and the variable `variable`.
    #[must_use]
    pub fn cell(&self, time: usize, variable: usize) -> &[f64] {
        &self.cells[time * self.variables.len() + variable]
    }

    /// The cells in the order of the times and, within a time, of the variables.
    #[must_use]
    pub fn cells(&self) -> &[Vec<f64>] {
        &self.cells
    }

    /// Reserves the memory of `additional` more replicates.
    pub fn reserve(&mut self, additional: usize) {
        for cell in &mut self.cells {
            cell.reserve(additional);
        }
    }

    /// Appends replicates: `values` holds for each replicate its trajectory, a row per time
    /// with a value per variable (`times * variables` values a replicate).
    ///
    /// # Errors
    ///
    /// If the count of the values is no whole number of replicates or a value is not finite:
    /// the characteristic function is one of bounded real values.
    pub fn push(&mut self, values: &[f64]) -> Result<(), Error> {
        let per_replicate = self.cells.len();
        if !values.len().is_multiple_of(per_replicate) {
            return Err(Error::invalid(format!(
                "{} values are no whole number of replicates of {} times and {} variables",
                values.len(),
                self.times.len(),
                self.variables.len()
            )));
        }
        if let Some(at) = values.iter().position(|x| !x.is_finite()) {
            let cell = at % per_replicate;
            return Err(Error::invalid(format!(
                "the value {} of the variable {} at the time {} of the replicate {} is not finite",
                values[at],
                self.variables[cell % self.variables.len()],
                self.times[cell / self.variables.len()],
                self.size() + at / per_replicate
            )));
        }
        self.reserve(values.len() / per_replicate);
        for replicate in values.chunks_exact(per_replicate) {
            for (cell, value) in self.cells.iter_mut().zip(replicate) {
                cell.push(*value);
            }
        }
        Ok(())
    }

    /// The part of the sample at the times of the indices `times`: the same replicates.
    ///
    /// # Panics
    ///
    /// If the range exceeds the times of the sample.
    #[must_use]
    pub fn part(&self, times: std::ops::Range<usize>) -> Self {
        let n = self.variables.len();
        Self {
            variables: self.variables.clone(),
            times: self.times[times.clone()].to_vec(),
            cells: self.cells[times.start * n..times.end * n].to_vec(),
        }
    }

    /// The sample of the replicates `range`.
    ///
    /// # Panics
    ///
    /// If the range exceeds the sample.
    #[must_use]
    pub fn subsample(&self, range: std::ops::Range<usize>) -> Self {
        Self {
            variables: self.variables.clone(),
            times: self.times.clone(),
            cells: self
                .cells
                .iter()
                .map(|cell| cell[range.clone()].to_vec())
                .collect(),
        }
    }

    /// The sample of the replicates `indices`, in their order.
    ///
    /// # Panics
    ///
    /// If an index exceeds the sample.
    #[must_use]
    pub fn select(&self, indices: &[u32]) -> Self {
        Self {
            variables: self.variables.clone(),
            times: self.times.clone(),
            cells: self
                .cells
                .iter()
                .map(|cell| indices.iter().map(|i| cell[*i as usize]).collect())
                .collect(),
        }
    }

    /// Rounds every value to `sig_figs` significant figures, the precision a simulator
    /// writes its results with: samples of two simulators are compared at the precision of
    /// the coarser one.
    pub fn round(&mut self, sig_figs: u32) {
        self.round_from(0, sig_figs);
    }

    /// [`Sample::round`] for the replicates from `first` on.
    pub fn round_from(&mut self, first: usize, sig_figs: u32) {
        let round = |cell: &mut Vec<f64>| {
            for value in cell.iter_mut().skip(first) {
                *value = round_sig(*value, sig_figs);
            }
        };
        #[cfg(feature = "parallel")]
        {
            use rayon::prelude::*;
            self.cells.par_iter_mut().for_each(round);
        }
        #[cfg(not(feature = "parallel"))]
        self.cells.iter_mut().for_each(round);
    }
}

/// `x` rounded to `sig_figs` significant figures (to the nearest, ties to even, as a decimal
/// print of the precision does).
#[must_use]
pub fn round_sig(x: f64, sig_figs: u32) -> f64 {
    if x == 0.0 || !x.is_finite() || sig_figs == 0 || sig_figs >= 17 {
        return x;
    }
    // a whole number of no more digits than the figures is its own rounding: the counts of
    // a stochastic simulation, without the print of a decimal number and its reading
    if x.fract() == 0.0 && x.abs() < 10f64.powi(sig_figs as i32) {
        return x;
    }
    format!("{:.*e}", sig_figs as usize - 1, x)
        .parse()
        .unwrap_or(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Sample {
        let mut sample = Sample::new(vec!["a".into(), "b".into()], vec![0.0, 1.0, 2.0]).unwrap();
        // two replicates: rows of times, columns of variables
        sample
            .push(&[
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0,
            ])
            .unwrap();
        sample
    }

    #[test]
    fn a_cell_holds_its_replicates() {
        let sample = sample();
        assert_eq!(sample.size(), 2);
        assert_eq!(sample.cell(0, 0), [1.0, 10.0]);
        assert_eq!(sample.cell(1, 1), [4.0, 40.0]);
        assert_eq!(sample.cell(2, 0), [5.0, 50.0]);
        assert_eq!(sample.subsample(1..2).cell(2, 1), [60.0]);
        assert_eq!(sample.select(&[1, 0]).cell(0, 1), [20.0, 2.0]);
    }

    #[test]
    fn values_which_do_not_fit_are_refused() {
        let mut sample = sample();
        assert!(sample.push(&[1.0; 5]).is_err());
        let error = sample
            .push(&[1.0, 2.0, 3.0, f64::NAN, 5.0, 6.0])
            .unwrap_err();
        assert!(
            error.to_string().contains("variable b at the time 1"),
            "{error}"
        );
        assert!(Sample::new(vec!["a".into(), "a".into()], vec![0.0]).is_err());
        assert!(Sample::new(vec![], vec![0.0]).is_err());
    }

    #[test]
    fn rounding_keeps_the_significant_figures() {
        assert_eq!(round_sig(123.456, 4), 123.5);
        assert_eq!(round_sig(-0.000123456, 2), -0.00012);
        assert_eq!(round_sig(1e300, 3), 1e300);
        assert_eq!(round_sig(0.0, 3), 0.0);
        assert_eq!(round_sig(999.96, 4), 1000.0);
        // whole numbers: unchanged up to the figures, rounded above them
        assert_eq!(round_sig(999_999.0, 6), 999_999.0);
        assert_eq!(round_sig(-1_000_001.0, 6), -1_000_000.0);
        assert_eq!(round_sig(1_234_567.0, 6), 1_234_570.0);
        let print =
            |x: f64, figures: usize| -> f64 { format!("{:.*e}", figures - 1, x).parse().unwrap() };
        for figures in 1..=16u32 {
            for x in [
                1.0,
                7.0,
                10.0,
                99.0,
                100.0,
                123_456.0,
                999_999.0,
                1e6,
                1e15,
                9_007_199_254_740_991.0,
            ] {
                assert_eq!(
                    round_sig(x, figures).to_bits(),
                    print(x, figures as usize).to_bits()
                );
                assert_eq!(
                    round_sig(-x, figures).to_bits(),
                    print(-x, figures as usize).to_bits()
                );
            }
        }
    }
}
