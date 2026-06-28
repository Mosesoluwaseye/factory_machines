pub fn minimum_time_binary_search(machines: &[u64], target: u64) -> u64 {
    let mut low = 0;
    let mut high = machines.iter().min().unwrap() * target;

    while low < high {
        let mid = low + (high - low) / 2;

        let mut products = 0u64;

        for &machine in machines {
            products += mid / machine;

            if products >= target {
                break;
            }
        }

        if products >= target {
            high = mid;
        } else {
            low = mid + 1;
        }
    }

    low
}

pub fn minimum_time_linear_search(machines: &[u64], target: u64) -> u64 {
    let mut time = 0u64;

    loop {
        let mut products = 0u64;

        for &machine in machines {
            products += time / machine;
        }

        if products >= target {
            return time;
        }

        time += 1;
    }
}