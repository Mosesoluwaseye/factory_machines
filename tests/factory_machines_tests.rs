use factory_machines::{minimum_time_binary_search, minimum_time_linear_search};

#[test]
fn example_case() {
    let machines = [3, 2, 5];

    assert_eq!(minimum_time_binary_search(&machines, 7), 8);
    assert_eq!(minimum_time_linear_search(&machines, 7), 8);
}

#[test]
fn single_machine() {
    let machines = [4];

    assert_eq!(minimum_time_binary_search(&machines, 5), 20);
    assert_eq!(minimum_time_linear_search(&machines, 5), 20);
}

#[test]
fn compare_algorithms() {
    let machines = [2, 3, 7];

    assert_eq!(
        minimum_time_binary_search(&machines, 20),
        minimum_time_linear_search(&machines, 20)
    );
}

#[test]
fn multiple_machines() {
    let machines = [1, 3, 4];

    assert_eq!(
        minimum_time_binary_search(&machines, 10),
        minimum_time_linear_search(&machines, 10)
    );
}