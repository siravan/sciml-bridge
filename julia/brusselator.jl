using JSON
using ModelingToolkit, Catalyst

include("jsonify.jl")

brusselator = @reaction_network begin
    A, ∅ --> X
    1, 2X + Y --> 3X
    B, X --> Y
    1, X --> ∅
end

sys = convert(ODESystem, brusselator)

open("models/brusselator.json", "w") do fd
    write(fd, JSON.json(dictify_ode(sys)))
end
