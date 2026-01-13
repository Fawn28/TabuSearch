// Calculates total cost of a tour using the distance matrix
fn tour_cost(tour: &Vec<usize>, dist: &Vec<Vec<i32>>) -> i32 {
    let mut cost = 0;
    for i in 0..tour.len() - 1{
        cost += dist[tour[i]][tour[i+1]];
    }
    cost
}

// Returns a new tour where the vertices are swapped at i and j
fn swap(tour: &Vec<usize>, i: usize, j: usize) -> Vec<usize> {
    let mut new_tour = tour.clone();
    new_tour.swap(i,j);
    new_tour
}

fn is_tabu(tabu_list: &Vec<(usize,usize)>, i: usize, j: usize) -> bool {
    tabu_list.contains(&(i,j)) || tabu_list.contains(&(j,i))
}

fn tabu_search(dist: &Vec<Vec<i32>>, max_iter: usize, tabu_tenure: usize) -> Vec<usize> {
    let n = dist.len();
    
    // Push 0 to create a full tour
    let mut current: Vec<usize> = (0..n).collect();
    current.push(0);
    println!("Current: {:?}", current);

    let mut best_tour = current.clone();
    let mut best_cost = tour_cost(&best_tour, dist);

    let mut tabu_list: Vec<(usize,usize)> = Vec::new();

    // Main Tabu search loop: explore neighborhoods for max_iter iterations
    for iter in 0..max_iter {
        let mut best_candidate_tour = None;
        let mut best_candidate_cost = i32::MAX;
        let mut best_move = (0,0);
        
        // Iterate through swapped vertices
        for i in 1..n - 1{
            for j in i + 1..n{
                // Generate the tour and cost of the swapped i and j vertices
                let candidate_tour = swap(&current, i, j);
                let candidate_cost = tour_cost(&candidate_tour, dist);

                let tabu = is_tabu(&tabu_list, i , j);
                
                //Skip tabu moves unless it imporves the global best cost
                if tabu && candidate_cost >= best_cost{
                    continue;
                } 
                
                //Keep the best candidate tour and cost for this iteration
                if candidate_cost < best_candidate_cost {
                    best_candidate_tour = Some(candidate_tour);
                    best_candidate_cost = candidate_cost;
                    best_move = (i, j);
                }


            }
        }
        // Move to the best candidate found in this iteration
        if let Some(next) = best_candidate_tour{
            current = next;
        }
        // Update global best if current candidate improves it
        if best_candidate_cost < best_cost {
            best_tour = current.clone(); 
            best_cost = best_candidate_cost;
        }

        // Add the selected move to tabu list and update tabu tenure
        tabu_list.push(best_move);
        if tabu_list.len() > tabu_tenure {
            tabu_list.remove(0);
        }

        println!("Iteration {}, Current Cost: {}", iter + 1, tour_cost(&current, &dist));

    }
    return best_tour;
}

fn main() {
<<<<<<< HEAD
    let max_iter = 25;
    let tenure = 5;
    let dist1 = vec![
        vec![0, 2, 9, 10],
        vec![2, 0, 6, 4],
        vec![9, 6, 0, 3],
        vec![10, 4, 3, 0]
    ];
    let dist2 = vec![
=======
    // Can change these values
    let max_iter = 50;
    let tenure = 10
    let dist = vec![
>>>>>>> submission/master
        vec![0, 2, 9, 10, 7, 3, 8, 6, 4, 5],
        vec![2, 0, 8, 9, 6, 4, 7, 5, 3, 6],
        vec![9, 8, 0, 7, 5, 6, 4, 3, 2, 8],
        vec![10, 9, 7, 0, 4, 5, 3, 2, 6, 7],
        vec![7, 6, 5, 4, 0, 3, 2, 8, 5, 6],
        vec![3, 4, 6, 5, 3, 0, 7, 4, 6, 2],
        vec![8, 7, 4, 3, 2, 7, 0, 5, 9, 4],
        vec![6, 5, 3, 2, 8, 4, 5, 0, 3, 7],
        vec![4, 3, 2, 6, 5, 6, 9, 3, 0, 8],
        vec![5, 6, 8, 7, 6, 2, 4, 7, 8, 0],
    ];

<<<<<<< HEAD
    let best = tabu_search(&dist2,max_iter,tenure);
    let cost = tour_cost(&best,&dist2);
=======
    let best = tabu_search(&dist,max_iter, tenure);
    let cost = tour_cost(&best,&dist);
>>>>>>> submission/master

    println!("Best tour: {:?}",best);
    println!("Cost: {}", cost);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_matrix() -> Vec<Vec<i32>> {
        vec![
            vec![0, 2, 9, 10],
            vec![2, 0, 6, 4],
            vec![9, 6, 0, 3],
            vec![10, 4, 3, 0],
        ]
    }

    #[test]
    fn test_tour_cost() {
        let dist = example_matrix();
        let tour = vec![0, 1, 2, 3, 0];
        let cost = tour_cost(&tour, &dist);

        assert_eq!(cost, 21);
    }

    #[test]
    fn test_swap() {
        let tour = vec![0, 1, 2, 3, 0];
        let swapped = swap(&tour, 1, 2); //swap index 1 and 2
                                         //
        assert_eq!(swapped, vec![0, 2, 1, 3, 0])
    }

    #[test]
    fn test_is_tabu() {
        let tabu_list = vec![(1, 2), (2, 3)];

        assert_eq!(is_tabu(&tabu_list,1,2),true);
        assert_eq!(is_tabu(&tabu_list,2,3),true);
        assert_eq!(is_tabu(&tabu_list,1,3),false);
    }

    #[test]
    fn test_tabu_aspiration() {
        let tabu_list = vec![(1, 2)];
        let dist = example_matrix();
        let global_best_cost = i32::MAX;
        let candidate_tour = swap(&vec![0,1,2,3,0], 1, 2);
        let candidate_cost = tour_cost(&candidate_tour, &dist);

        let tabu = is_tabu(&tabu_list, 1, 2);

        // Assert candidate is tabu
        assert!(tabu, "Move (1,2) should be tabu");

        // Aspiration: tabu move allowed if it improves global best
        let allowed = !tabu || candidate_cost < global_best_cost;
        assert!(allowed, "Aspiration should allow the move even if it's tabu");
    }

    #[test]
    fn test_tabu_search_improves_initial() {
        let dist = example_matrix();
        let initial_tour = vec![0,1,2,3,0];
        let initial_cost = tour_cost(&initial_tour, &dist);

        let best_tour = tabu_search(&dist, 100, 3);
        let best_cost = tour_cost(&best_tour, &dist);

        assert!(best_cost <= initial_cost);
    }

    #[test]
    fn test_solution_validity() {
        let dist = example_matrix();
        let best_tour = tabu_search(&dist, 100, 3);
        let n = dist.len();

        assert_eq!(best_tour[0], best_tour[n]);
        let mut visited = best_tour[1..n].to_vec();
        visited.sort();
        let expected: Vec<usize> = (1..n).collect();
        assert_eq!(visited, expected);
    }
}

