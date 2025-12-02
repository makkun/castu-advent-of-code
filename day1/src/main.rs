use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];
    let contents = fs::read_to_string(file_path);
    match contents {
        Ok(text) => {
            let mut zero_hits: i32 = 0;
            let elems: Vec<i32> = text
                .split("\n")
                .map(|command| {
                    if command.starts_with("L") {
                        -command[1..].parse::<i32>().unwrap()
                    } else if command.starts_with("R") {
                        command[1..].parse::<i32>().unwrap()
                    } else {
                        0
                    }
                })
                .collect();
            let result: Vec<i32> = elems
                .into_iter()
                .scan(50, |acc, x| {
                    let mut pos: i32 = if x > 0 { *acc } else { (100 - *acc) };
                    pos = pos.rem_euclid(100);
                    println!(
                        "{} {}. hits: {}",
                        (*acc as i32).rem_euclid(100),
                        x,
                        (if x > 0 { x } else { -x } + pos) / 100
                    );
                    zero_hits += ((if x > 0 { x } else { -x }) + pos) / 100;
                    *acc += x;
                    Some((*acc as i32).rem_euclid(100))
                })
                .collect();
            println!(
                "Zero stops: {:?}",
                result.iter().filter(|&n| *n == 0).count()
            );
            println!("Zero hits: {:?}", zero_hits);
            //println!("{:?}", result);
        }
        Err(err) => {
            println!("Error: {}", err);
        }
    }
}
