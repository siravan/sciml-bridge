using JSON
using ModelingToolkit
using ModelingToolkit: t_nounits as t, D_nounits as D

include("jsonify.jl")

@variables x(t) y(t) z(t)
@parameters σ ρ β

eqs = [
    D(x) ~ σ * (y - x),
    D(y) ~ x * (ρ - z) - y,
    D(z) ~ x * y - β * z
]

@mtkcompile sys = System(eqs, t)

open("models/lorenz.json", "w") do fd
    write(fd, JSON.json(dictify_ode(sys)))
end
