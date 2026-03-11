using JSON
using ModelingToolkit, Catalyst

include("jsonify.jl")

model = @reaction_network begin
    kB, S + E --> SE
    kD, SE --> S + E
    kP, SE --> P + E
end

sys = convert(ODESystem, model)

open("models/catalyst.json", "w") do fd
    write(fd, JSON.json(dictify_ode(sys)))
end
