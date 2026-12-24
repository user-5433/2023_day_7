use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

struct Hand{
    value: String,
    bid: i32,
}

fn get_kind(value:&str)->i32{
    let mut char_count: HashMap<char, usize> = HashMap::new();

    for c in value.chars() {
        *char_count.entry(c).or_insert(0) += 1;
    }

    let mut counts: Vec<usize> = char_count.values().copied().collect();
    counts.sort_unstable_by(|a, b| b.cmp(a));

    match counts.as_slice() {
        [5] => 7,             
        [4, 1] => 6,          
        [3, 2] => 5,          
        [3, 1, 1] => 4,      
        [2, 2, 1] => 3,       
        [2, 1, 1, 1] => 2,    
        _ => 1,              
    }
}

fn mapped_hands(get_kind_fn: fn(&str) -> i32) -> io::Result<HashMap<i32, Vec<Hand>>> {
    let file = File::open("data.txt")?;
    let reader = BufReader::new(file);
    let mut res: HashMap<i32, Vec<Hand>> = HashMap::new();

    for line in reader.lines() {
        let line = line?;

        let mut parts = line.split_whitespace();
        let value = parts.next().ok_or(io::ErrorKind::InvalidData)?;
        let bid = parts.next().ok_or(io::ErrorKind::InvalidData)?;

        let kind = get_kind_fn(value);

        let bid = bid
            .parse::<i32>()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        res.entry(kind).or_default().push(Hand {
            value: value.to_string(),
            bid,
        });
    }

    Ok(res)
}

fn get_value() -> io::Result<i32> {
    let mut kind_to_hands = mapped_hands(get_kind)?;
    let char_values: HashMap<char, u8> = HashMap::from([
        ('2', 2), ('3', 3), ('4', 4), ('5', 5), ('6', 6),
        ('7', 7), ('8', 8), ('9', 9), ('T', 10), ('J', 11),
        ('Q', 12), ('K', 13), ('A', 14),
    ]);
    let mut kinds: Vec<i32> = kind_to_hands.keys().copied().collect();
    kinds.sort_unstable();

    let mut total = 0;
    let mut rank = 1; 

    for kind in kinds {
        if let Some(hands) = kind_to_hands.get_mut(&kind) {
            hands.sort_by_key(|hand| {
                hand.value
                    .chars()
                    .map(|c| char_values[&c])
                    .collect::<Vec<u8>>()
            });

            for hand in hands {
                total += rank * hand.bid;
                rank += 1; 
            }
        }
    }

    Ok(total)
}

fn get_kind_2(value:&str)->i32{
    let mut char_count: HashMap<char, usize> = HashMap::new();

    for c in value.chars() {
        *char_count.entry(c).or_insert(0) += 1;
    }

    let j_counts = char_count.remove(&'J').unwrap_or(0);

    if j_counts == 5 {
        return 7;
    }

    let mut counts: Vec<usize> = char_count.values().copied().collect();
    counts.sort_unstable_by(|a, b| b.cmp(a));

    counts[0] += j_counts;

    match counts.as_slice() {
        [5] => 7,
        [4, 1] => 6,
        [3, 2] => 5,
        [3, 1, 1] => 4,
        [2, 2, 1] => 3,
        [2, 1, 1, 1] => 2,
        _ => 1,
    }
}

fn get_value_2() -> io::Result<i32> {
    let mut kind_to_hands = mapped_hands(get_kind_2)?;
    let char_values: HashMap<char, u8> = HashMap::from([
        ('J', 1), ('2', 2), ('3', 3), ('4', 4), ('5', 5), 
        ('6', 6), ('7', 7), ('8', 8), ('9', 9), ('T', 10), 
        ('Q', 12), ('K', 13), ('A', 14),
    ]);
    let mut kinds: Vec<i32> = kind_to_hands.keys().copied().collect();
    kinds.sort_unstable();
    let mut total = 0;
    let mut rank = 1; 

    for kind in kinds {
        if let Some(hands) = kind_to_hands.get_mut(&kind) {
            hands.sort_by_key(|hand| {
                hand.value
                    .chars()
                    .map(|c| char_values[&c])
                    .collect::<Vec<u8>>()
            });

            for hand in hands {
                total += rank * hand.bid;
                rank += 1; 
            }
        }
    }

    Ok(total)
}


fn main() {
    match get_value() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
    match get_value_2() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}
