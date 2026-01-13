# Tabu Search Runner

This is a Rust implementation of the **Tabu Search** for solving combinatorial optimization problems such as the Travelling Salesman Problem (TSP).

The `main` function demonstrates how to execute the algorithm with example distance matrices.

## How to Run

1. Clone repo and 'cargo run'

2. In the `main` function you may change the variable to your liking to see how the algorithm runs with different parameters.
  - There are 2 example adjacency matrices in `main` called 'dist1' and 'dist2' so that you may pass them as arguments into `tabu_search` and `tour_cost`.
