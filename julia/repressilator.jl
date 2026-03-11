using JSON
using ModelingToolkit, Catalyst

include("jsonify.jl")

repressilator = @reaction_network begin
    hillr(Z,v,K,n), ∅ --> X
    hillr(X,v,K,n), ∅ --> Y
    hillr(Y,v,K,n), ∅ --> Z
    d, (X, Y, Z) --> ∅
end

sys = convert(ODESystem, repressilator)

open("models/repressilator.json", "w") do fd
    write(fd, JSON.json(dictify_ode(sys)))
end
