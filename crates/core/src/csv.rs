//! A sample as text: comma separated values with the header `replicate,time,<variables>`
//! and one row per replicate and time, the rows of a replicate together and in the order of
//! the times.

use crate::{Error, Sample};

impl Sample {
    /// The sample as comma separated values.
    #[must_use]
    pub fn to_csv(&self) -> String {
        let mut text = String::from("replicate,time");
        for name in self.variables() {
            text.push(',');
            text.push_str(name);
        }
        text.push('\n');
        for replicate in 0..self.size() {
            for (t, time) in self.times().iter().enumerate() {
                text.push_str(&format!("{replicate},{time}"));
                for v in 0..self.variables().len() {
                    text.push_str(&format!(",{}", self.cell(t, v)[replicate]));
                }
                text.push('\n');
            }
        }
        text
    }

    /// Reads a sample of comma separated values. The times are the ones of the first
    /// replicate, which every other replicate repeats in the same order.
    ///
    /// # Errors
    ///
    /// For a text of another header, a row which is no numbers, or replicates of different
    /// times.
    pub fn from_csv(text: &str) -> Result<Self, Error> {
        let mut lines = text.lines().filter(|line| !line.trim().is_empty());
        let header: Vec<&str> = lines
            .next()
            .ok_or_else(|| Error::invalid("an empty sample file"))?
            .split(',')
            .map(str::trim)
            .collect();
        if header.len() < 3 || header[0] != "replicate" || header[1] != "time" {
            return Err(Error::invalid(
                "a sample file starts with the header replicate,time,<variables>",
            ));
        }
        let variables: Vec<String> = header[2..].iter().map(|name| (*name).to_string()).collect();
        let mut replicates: Vec<(String, Vec<f64>, Vec<f64>)> = Vec::new();
        for (number, line) in lines.enumerate() {
            let fields: Vec<&str> = line.split(',').map(str::trim).collect();
            let wrong = |what: &str| Error::invalid(format!("row {}: {what}", number + 2));
            if fields.len() != header.len() {
                return Err(wrong(&format!(
                    "{} fields for {} columns",
                    fields.len(),
                    header.len()
                )));
            }
            let numbers: Vec<f64> = fields[1..]
                .iter()
                .map(|field| field.parse::<f64>())
                .collect::<Result<_, _>>()
                .map_err(|_| wrong("a field is no number"))?;
            if replicates.last().is_none_or(|last| last.0 != fields[0]) {
                if replicates.iter().any(|r| r.0 == fields[0]) {
                    return Err(wrong("the rows of a replicate are not together"));
                }
                replicates.push((fields[0].to_string(), Vec::new(), Vec::new()));
            }
            let replicate = replicates.last_mut().expect("the replicate of the row");
            replicate.1.push(numbers[0]);
            replicate.2.extend(&numbers[1..]);
        }
        let Some(first) = replicates.first() else {
            return Err(Error::invalid("a sample file without replicates"));
        };
        let mut sample = Sample::new(variables, first.1.clone())?;
        for (name, times, values) in &replicates {
            if times != sample.times() {
                return Err(Error::invalid(format!(
                    "the replicate {name} has other times than the first replicate"
                )));
            }
            sample.push(values)?;
        }
        Ok(sample)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sample_survives_its_text() {
        let mut sample = Sample::new(vec!["a".into(), "b".into()], vec![0.0, 0.5]).unwrap();
        sample
            .push(&[1.0, 2.5, 3.0, 4.0, 1e-7, 6.0, 7.0, 8.0])
            .unwrap();
        let text = sample.to_csv();
        assert!(text.starts_with("replicate,time,a,b\n0,0,1,2.5\n0,0.5,3,4\n1,0,0.0000001,6\n"));
        assert_eq!(Sample::from_csv(&text).unwrap(), sample);
        assert!(Sample::from_csv("time,a\n0,1\n").is_err());
        assert!(Sample::from_csv("replicate,time,a\n0,0,1\n1,1,1\n").is_err());
        assert!(Sample::from_csv("replicate,time,a\n0,0,x\n").is_err());
        assert!(Sample::from_csv("replicate,time,a\n0,0,1\n1,0,1\n0,1,1\n").is_err());
    }
}
