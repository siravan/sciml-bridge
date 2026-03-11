use anyhow::Result;

use symbolica::domains::float::Complex;
use symbolica::domains::rational::Rational;
use symbolica::{evaluate::FunctionMap, symbol};
use symbolica_ode::{ARKodeSolver, ODESystem};

use gnuplot::{Caption, Color, Figure};

mod model;

use crate::model::Model;

fn solve_lorenz() -> Result<(Vec<f64>, Vec<f64>)> {
    let s = std::fs::read_to_string("models/lorenz.json")?;
    let model = Model::load(&s)?;

    let (params, system) = model.transform()?;

    let mut function_map: FunctionMap = FunctionMap::new();

    function_map.add_constant(symbol!("σ").into(), Complex::from(Rational::from((10, 1))));
    function_map.add_constant(symbol!("ρ").into(), Complex::from(Rational::from((28, 1))));
    function_map.add_constant(symbol!("β").into(), Complex::from(Rational::from((8, 3))));

    let sys = ODESystem::new(system, params, function_map).expect("Failed to create ODE system");

    let mut ark_solver =
        ARKodeSolver::new(sys, &[1.0, 1.0, 1.0], 0.0).expect("Failed to create ARKode solver");

    let mut x: Vec<f64> = Vec::new();
    let mut y: Vec<f64> = Vec::new();

    for t in 0..10000 {
        let res = ark_solver.evolve(t as f64 * 0.01, 0.001);

        if t > 50 {
            x.push(res[0]);
            y.push(res[2]);
        }
    }

    Ok((x, y))
}

fn plot_lorenz() -> Result<()> {
    let mut fg = Figure::new();

    let (x, y) = solve_lorenz()?;

    fg.axes2d()
        .lines(&x, &y, &[Caption("Lorenz"), Color("black".into())]);
    fg.show()?;

    Ok(())
}

fn solve_catalyst() -> Result<(Vec<f64>, Vec<f64>)> {
    let s = std::fs::read_to_string("models/catalyst_simple.json")?;
    let model = Model::load(&s)?;

    let (params, system) = model.transform()?;

    let mut function_map: FunctionMap = FunctionMap::new();

    function_map.add_constant(
        symbol!("kB").into(),
        Complex::from(Rational::from((1, 100))),
    );
    function_map.add_constant(symbol!("kD").into(), Complex::from(Rational::from((1, 10))));
    function_map.add_constant(symbol!("kP").into(), Complex::from(Rational::from((1, 10))));

    let sys = ODESystem::new(system, params, function_map).expect("Failed to create ODE system");

    let mut ark_solver = ARKodeSolver::new(sys, &[50.0, 10.0, 0.0, 0.0], 0.0)
        .expect("Failed to create ARKode solver");

    let mut x: Vec<f64> = Vec::new();
    let mut y: Vec<f64> = Vec::new();

    for t in 0..1000 {
        let res = ark_solver.evolve(t as f64 * 0.1, 0.01);

        if t > 50 {
            x.push(t as f64);
            y.push(res[2]);
        }
    }

    Ok((x, y))
}

fn plot_catalyst() -> Result<()> {
    let mut fg = Figure::new();

    let (x, y) = solve_catalyst()?;

    fg.axes2d()
        .lines(&x, &y, &[Caption("Lorenz"), Color("black".into())]);
    fg.show()?;

    Ok(())
}

fn solve_brusselator() -> Result<(Vec<f64>, Vec<f64>)> {
    let s = std::fs::read_to_string("models/brusselator.json")?;
    let model = Model::load(&s)?;

    let (params, system) = model.transform()?;

    let mut function_map: FunctionMap = FunctionMap::new();

    function_map.add_constant(symbol!("A").into(), Complex::from(Rational::from((1, 1))));
    function_map.add_constant(symbol!("B").into(), Complex::from(Rational::from((9, 5))));

    let sys = ODESystem::new(system, params, function_map).expect("Failed to create ODE system");

    let mut ark_solver =
        ARKodeSolver::new(sys, &[1.0, 1.0, 1.0], 0.0).expect("Failed to create ARKode solver");

    let mut x: Vec<f64> = Vec::new();
    let mut y: Vec<f64> = Vec::new();

    for t in 0..10000 {
        let res = ark_solver.evolve(t as f64 * 0.01, 0.001);

        x.push(t as f64);
        y.push(res[0]);
    }

    Ok((x, y))
}

fn plot_brusselator() -> Result<()> {
    let mut fg = Figure::new();

    let (x, y) = solve_brusselator()?;

    fg.axes2d()
        .lines(&x, &y, &[Caption("Brusselator"), Color("black".into())]);
    fg.show()?;

    Ok(())
}

fn solve_repressilator() -> Result<(Vec<f64>, Vec<f64>)> {
    let s = std::fs::read_to_string("models/repressilator.json")?;
    let model = Model::load(&s)?;

    let (params, system) = model.transform()?;

    let mut function_map: FunctionMap = FunctionMap::new();

    function_map.add_constant(symbol!("v").into(), Complex::from(Rational::from((10, 1))));
    function_map.add_constant(symbol!("K").into(), Complex::from(Rational::from((20, 1))));
    function_map.add_constant(symbol!("n").into(), Complex::from(Rational::from((3, 1))));
    function_map.add_constant(symbol!("d").into(), Complex::from(Rational::from((1, 10))));

    let sys = ODESystem::new(system, params, function_map).expect("Failed to create ODE system");

    let mut ark_solver =
        ARKodeSolver::new(sys, &[50.0, 15.0, 15.0], 0.0).expect("Failed to create ARKode solver");

    let mut x: Vec<f64> = Vec::new();
    let mut y: Vec<f64> = Vec::new();

    for t in 0..10000 {
        let res = ark_solver.evolve(t as f64 * 0.1, 0.01);

        x.push(t as f64);
        y.push(res[0]);
    }

    Ok((x, y))
}

fn plot_repressilator() -> Result<()> {
    let mut fg = Figure::new();

    let (x, y) = solve_repressilator()?;

    fg.axes2d()
        .lines(&x, &y, &[Caption("Repressilator"), Color("black".into())]);
    fg.show()?;

    Ok(())
}

fn main() -> Result<()> {
    plot_lorenz()?;
    plot_catalyst()?;
    plot_brusselator()?;
    plot_repressilator()?;
    Ok(())
}

// fn main() {
//     let fu = parse!("1 - (w + 1)*u + v*u^2");
//     let fv = parse!("w*u - v*u^2");
//     let fw = parse!("100*(3.4 - w) - u*w");

//     let system = vec![fu.clone(), fv.clone(), fw.clone()];
//     let params = vec![parse!("u"), parse!("v"), parse!("w")];
//     let function_map = FunctionMap::new();

//     let ode_system =
//         ODESystem::new(system, params, function_map).expect("Failed to create ODE system");

//     let mut ark_solver = ARKodeSolver::new(ode_system, &[1.2, 3.1, 3.0], 0.0)
//         .expect("Failed to create ARKode solver");

//     let res = ark_solver.evolve(10.0, 0.1);

//     println!("Final state at t=10.0: {:?}", res);
// }
