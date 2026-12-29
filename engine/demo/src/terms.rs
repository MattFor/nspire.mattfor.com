//! The sequences of a Graphs page, from the program's own model.

use nspire_math::eval::{NoEnvironment, Num, UserFunction, Value, compile};
use nspire_math::format::AngleMode;
use nspire_math::{MathNode, parse, same_name};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::model::sequence::{Rule, Sequences};
use crate::{Letters, UNREADABLE, calc};

/// The sequences `u1`, … with their first terms and ranges, and the letters that they read.
#[wasm_bindgen]
pub struct Terms {
	names: Vec<String>,
	bodies: Vec<MathNode>,
	initial: Vec<Vec<f64>>,
	ranges: Vec<[i64; 3]>,
	letters: Vec<(String, f64)>,
}

struct Values<'a>(&'a [(String, f64)]);

impl nspire_math::eval::Environment for Values<'_> {
	fn variable(&self, name: &str) -> Option<Value> {
		let letter = self.0.iter().find(|(n, _)| same_name(n, name))?;
		Some(Value::Number(Num::Approx(letter.1)))
	}

	fn function(&self, name: &str) -> Option<UserFunction> {
		calc::function(name)
	}
}

/// The numbers in a list without its braces.
fn numbers(text: &str) -> Option<Vec<f64>> {
	let MathNode::List(items) = parse(&format!("{{{text}}}")).ok()? else {
		return None;
	};
	let value = |n: &MathNode| {
		compile(n, "", &NoEnvironment, AngleMode::Radian)
			.ok()
			.map(|f| f.eval(0.0))
	};
	items.iter().map(value).collect()
}

#[wasm_bindgen]
impl Terms {
	/// `ranges` has nmin, nmax and nstep of each sequence. The faults are those of the program.
	#[wasm_bindgen(constructor)]
	pub fn new(names: Vec<String>, bodies: Vec<String>, initial: Vec<String>, ranges: &[f64]) -> Result<Terms, String> {
		let whole = |v: f64| v.fract() == 0.0 && v.abs() < 1e9;
		let ranges: Vec<[i64; 3]> = ranges
			.chunks(3)
			.map(|r| match *r {
				[lo, hi, _] if !(whole(lo) && whole(hi)) => Err("Min and max must be integers"),
				[_, _, step] if !whole(step) || step <= 0.0 => Err("nStep must be a positive integer"),
				[lo, hi, _] if lo > hi => Err("Error: Invalid value(s).  Minimums must be smaller than maximums"),
				[lo, hi, step] => Ok([lo as i64, hi as i64, step as i64]),
				_ => Err("Invalid value(s)"),
			})
			.collect::<Result<_, _>>()?;
		let mut terms = Terms {
			names,
			bodies: bodies
				.iter()
				.map(|b| parse(b).map_err(|_| UNREADABLE))
				.collect::<Result<_, _>>()?,
			initial: initial
				.iter()
				.map(|t| {
					if t.trim().is_empty() {
						Some(Vec::new())
					} else {
						numbers(t)
					}
				})
				.collect::<Option<_>>()
				.ok_or("Invalid initial terms")?,
			ranges,
			letters: Vec::new(),
		};
		let asked = Letters::default();
		{
			let rules = terms.rules();
			let all = Sequences::new(&rules, &asked, AngleMode::Radian);
			if (0..rules.len()).any(|i| all.too_few_initial(i)) {
				return Err("Too few initial terms".to_owned());
			}
			all.terms();
		}
		terms.letters = asked.0.into_inner().into_iter().map(|n| (n, 1.0)).collect();
		Ok(terms)
	}

	pub fn letters(&self) -> Vec<String> {
		self.letters.iter().map(|(n, _)| n.clone()).collect()
	}

	pub fn set(&mut self, letter: usize, value: f64) {
		self.letters[letter].1 = value;
	}

	/// All sequences: `n, u(n), …` with NaN after each sequence.
	pub fn all(&self) -> Vec<f64> {
		let rules = self.rules();
		crate::joined(Sequences::new(&rules, &Values(&self.letters), AngleMode::Radian).terms())
	}

	/// The terms of one sequence over those of another, for n in a range.
	pub fn pairs(&self, x: String, y: String, first: f64, last: f64, step: f64) -> Vec<f64> {
		let rules = self.rules();
		let values = Values(&self.letters);
		let all = Sequences::new(&rules, &values, AngleMode::Radian);
		let pairs = all.pairs(&[x, y], [first as i64, last as i64, step as i64]);
		pairs.into_iter().flat_map(|(_, (x, y))| [x, y]).collect()
	}
}

impl Terms {
	fn rules(&self) -> Vec<Rule<'_>> {
		(0..self.names.len())
			.map(|i| Rule {
				name: &self.names[i],
				body: &self.bodies[i],
				initial: &self.initial[i],
				range: self.ranges[i],
			})
			.collect()
	}
}
