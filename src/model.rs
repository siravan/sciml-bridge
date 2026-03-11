use anyhow::{Result, anyhow};
use serde::Deserialize;
use std::collections::HashMap;

use symbolica::atom::Atom;
use symbolica::parse;

pub trait Transformer {
    fn transform(&self) -> Result<String>;
}

/// A defined (state or param) variable
#[derive(Debug, Clone, Deserialize, Eq, Hash, PartialEq)]
pub struct Variable {
    pub name: String,
}

/// Transforms the input tree to the intermediate representation (tree-like)
impl Transformer for Variable {
    fn transform(&self) -> Result<String> {
        Ok(self.name.clone())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type")]
pub enum Expr {
    Tree { op: String, args: Vec<Expr> },
    Const { val: f64 },
    Var { name: String },
}

impl Expr {
    /// Extracts the differentiated variable from the lhs of a diff eq
    pub fn diff_var(&self) -> Option<String> {
        if let Expr::Tree { args, op } = self {
            if op != "Differential" {
                return None;
            }
            if let Expr::Var { name } = &args[0] {
                return Some(name.clone());
            }
        };
        None
    }

    /// Extracts the regular variable from the lhs of an observable eq
    pub fn normal_var(&self) -> Option<String> {
        if let Expr::Var { name } = self {
            return Some(name.clone());
        };
        None
    }

    //**************** Transformations *****************//

    fn transform_unary(&self, op: &str, args: &[Expr]) -> Result<String> {
        let arg = args[0].transform()?;
        Ok(format!("{}({})", op, arg))
    }

    fn binary_op(op: &str, l: String, r: String) -> String {
        match op {
            "plus" => format!("({}) + ({})", l, r),
            "times" => format!("({}) * ({})", l, r),
            "minus" => format!("({}) - ({})", l, r),
            "divide" => format!("({}) / ({})", l, r),
            "power" => format!("({}) ^ ({})", l, r),
            _ => format!("{}({}, {})", op, l, r),
        }
    }

    fn transform_binary(&self, op: &str, args: &[Expr]) -> Result<String> {
        let l = args[0].transform()?;
        let r = args[1].transform()?;
        Ok(Self::binary_op(op, l, r))
    }

    /// Ternary operator is the conditional select operator
    fn transform_ternary(&self, op: &str, args: &[Expr]) -> Result<String> {
        if op != "ifelse" {
            return self.transform_poly(op, args);
        }

        let cond = args[0].transform()?;
        let true_val = args[1].transform()?;
        let false_val = args[2].transform()?;

        let expr = format!("if({}, {}, {})", cond, true_val, false_val);
        Ok(expr)
    }

    /// Addition and Multiplication can haev multiple arguments
    /// The intermediate tree has only unary and binary Strings
    fn transform_poly(&self, op: &str, args: &[Expr]) -> Result<String> {
        if !(op == "plus" || op == "times" || op == "min" || op == "max") {
            return Err(anyhow!("missing poly op: {}", op));
        }

        let n = args.len();

        if n == 1 {
            let x = args[0].transform()?;
            Ok(x)
        } else if n == 2 {
            let l = args[0].transform()?;
            let r = args[1].transform()?;
            Ok(Self::binary_op(op, l, r))
        } else {
            let l = self.transform_poly(op, &args[..n >> 1])?;
            let r = self.transform_poly(op, &args[n >> 1..])?;
            Ok(Self::binary_op(op, l, r))
        }
    }
}

impl Transformer for Expr {
    fn transform(&self) -> Result<String> {
        let dst = match self {
            Expr::Const { val } => format!("{}", val),
            Expr::Var { name } => format!("{}", name),
            Expr::Tree { op, args } => match args.len() {
                1 => self.transform_unary(op.as_str(), args)?,
                2 => self.transform_binary(op.as_str(), args)?,
                3 => self.transform_ternary(op.as_str(), args)?,
                _ => self.transform_poly(op.as_str(), args)?,
            },
        };
        Ok(dst)
    }
}

/// Represents lhs ~ rhs
#[derive(Debug, Clone, Deserialize)]
pub struct Equation {
    pub lhs: Expr,
    pub rhs: Expr,
}

impl Equation {
    fn transform(&self) -> Result<(Variable, String, bool)> {
        let (lhs, diff) = if let Some(var) = self.lhs.diff_var() {
            (Variable { name: var }, true)
        } else if let Some(var) = self.lhs.normal_var() {
            (Variable { name: var }, false)
        } else {
            return Err(anyhow!("lhs should be a variable"));
        };

        let rhs = self.rhs.transform()?;
        Ok((lhs, rhs, diff))
    }
}

/// Loads a model from a JSON file
#[derive(Debug, Deserialize)]
pub struct Model {
    iv: Variable,
    params: Vec<Variable>,
    states: Vec<Variable>,
    odes: Vec<Equation>,
    obs: Vec<Equation>,
}

impl Model {
    pub fn load(text: &str) -> Result<Model> {
        Ok(serde_json::from_str(text)?)
    }
}

impl Model {
    // state variables (params in Symbolica lingo)
    pub fn list_unknowns(&self) -> Vec<String> {
        self.states.iter().map(|p| p.name.clone()).collect()
    }

    // known parameters (constants in Symbolica lingo)
    // should be provided as constants by a `FunctionMap`
    pub fn list_knowns(&self) -> Vec<String> {
        self.params.iter().map(|p| p.name.clone()).collect()
    }

    pub fn independent_variable(&self) -> String {
        self.iv.name.clone()
    }

    pub fn transform(&self) -> Result<(Vec<Atom>, Vec<Atom>)> {
        assert!(self.obs.len() == 0);

        let mut eqs: HashMap<Variable, String> = HashMap::new();

        for eq in &self.odes {
            let (lhs, rhs, diff) = eq.transform()?;
            assert!(diff);
            eqs.insert(lhs, rhs);
        }

        let mut params: Vec<Atom> = Vec::new();

        for p in self.states.iter() {
            let v = p.transform()?;
            params.push(parse!(v));
        }

        let mut system: Vec<Atom> = Vec::new();

        for p in self.states.iter() {
            let eq = eqs.get(p).unwrap();
            system.push(parse!(eq));
        }

        Ok((params, system))
    }
}
