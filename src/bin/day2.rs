use itertools::Itertools;

const COLOURS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn colour_dist(c1: char, c2: char) -> usize {
    let i1 = COLOURS.iter().position(|&c| c == c1).unwrap();
    let i2 = COLOURS.iter().position(|&c| c == c2).unwrap();

    // in isize, it's simply i2 - i1, then we add 6 if it's negative.
    // rem_euclid returns values in [0, 5] but we want [1,6] so we sub one before
    // the division, then add it back in.

    // this does the same thing as isizes would be but keeps it positive only
    // proof: (i2 + 6) >= 6 >= i1 + 1
    (i2 + 6 - i1 - 1).rem_euclid(6) + 1
}

fn distance_travelled(chars: impl Iterator<Item = char>) -> usize {
    chars.tuple_windows().map(|(a, b)| colour_dist(a, b)).sum()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day2.txt").unwrap();

    // we always "start" at red, which is equivalent to adding r to the sequence
    // since we're about to consider pairs, the first pair will always be ('r', x)
    let chars = ['r']
        .into_iter()
        .chain(input.chars())
        .filter(|x| COLOURS.contains(x)); //strip newlines or spaces or other rubbish

    println!("p1: {}", distance_travelled(chars.clone()));

    //O(nlogn) solution (sorts)
    let colours_sort_order = "rvbgyo";
    let sorted = chars
        .clone()
        .sorted_unstable_by_key(|&x| colours_sort_order.chars().position(|y| x == y));

    let sorted_p2 = distance_travelled(sorted);

    //static solution, O(n)

    //stupid optimisation but I'm da joker baby. Could be a hashmap but I'm da joker baby.
    let mut buckets = [0; 255];
    for char in chars.clone() {
        buckets[char as usize] += 1;
    }

    // we always start at 'r'. Let's assume we have a sequence of every item. The
    // best way to sort it will be in reverse order, e.g rvbgyo, each of these being a distance
    // of 5. So if all items are present, this should be 25 (5 + 5 + 5 + 5 + 5)

    // Consider runs with _at most_ one of each item: The key insight comes from thinking about
    // what happens if one item in this sequence is missing: e.g we have rvb[]yo. From b to y will be only
    // 4, so missing out one item decreases the overall count by 1. Thus we can get the max distance from r by
    // multiplying the found elements by 5, and the unfound elements by -1. In the case of rvbyo, the total distance
    // will be 19 (5 + 5 + 5 + (-1) + 5).

    // an insight to simplify iteration is that this simple formula is independent of list traversal order, so
    // we don't need to reverse the list

    // In this problem, there is no need to return to r, so we can skip all elements at the 'end' of the order
    // e.g if we have rvbgyo (25 = 5 + 5 + 5 + 5), rvbgy (20 = 5 + 5 + 5 + 5) whereas rvbgo (19 = 5 + 5 + 5 + (-1) + 5).
    // This is what the `skip_while` is doing we also ignore 'r' for the same reason. If we returned to r we would
    // use the whole list and not have the skip_while.
    let dist: isize = COLOURS[1..]
        .iter()
        .skip_while(|&x| buckets[*x as usize] == 0)
        .map(|x| if buckets[*x as usize] > 0 { 5 } else { -1 })
        .sum();

    // now we've solved the case for at most one value, the key insight is that the general case
    // will _always_ consist of runs in the optimal order. Thus, for a run (e.g rrrrrr) to get
    // the internal distance we just need to multiply the number of pairs (length minus one)
    // with 6.
    let run_dists = buckets
        .iter()
        .filter(|&x| *x > 0)
        .map(|v| (v - 1) * 6)
        .sum::<usize>();

    //part 2 is the sum of the inter-run distance and the transition distance.
    let p2 = dist.cast_unsigned() + run_dists;

    assert_eq!(p2, sorted_p2);

    //Okay now let's compress this logic down to the point it barely makes sense any more
    //this could be some kind of bitmask probably
    //notably if we know which colours are present we can do this in O(1) time
    let mut present = [false; 7];
    for c in chars.clone() {
        present[COLOURS.iter().position(|&x| x == c).unwrap()] = true;
    }
    let first_present = present[1..].iter().position(|x| *x).unwrap_or(5);

    // this formula follows from the logic above. But we fold the +5 into the total counts,
    // (so each gets a +6), then each of the present values counts for -1 (which is 5 - first_present)
    let p2_const = input.len() * 6 + first_present - 5;

    assert_eq!(p2_const, p2);

    //okay let's do the bit nonsense

    // r, 11[100]10 -> 4
    // o, 11[011]11 -> 3
    // y, 11[110]01 -> 6
    // g, 11[001]11 -> 1
    // b, 11[000]10 -> 0
    // v, 11[101]10 -> 5

    // so we mask with 0011100 (28), bitshift down twice, then we have a unique number from 1 to 8.

    //bitmap with r=4,o=3,y=6,g=1,b=0,v=5
    let found: u8 = chars
        .clone()
        .map(|c| c as u8)
        .map(|c| c & 0b001_1100) //masked
        .map(|c| c >> 2) //shift down to give number from 1 to 8
        .fold(0, |val, c| val | 1 << c); // set the bit at index c

    let first_present = [4, 3, 6, 1, 0, 5]
        .into_iter()
        .map(|x| 1 << x)
        .position(|x: u8| found & x > 0)
        .unwrap_or(5);

    let p2_bitmap = input.len() * 6 + first_present - 5;
    assert_eq!(p2, p2_bitmap);

    //okay let's golf this solution, and make it impenetrable
    let magic = chars.fold(0, |acc, c| acc | 1 << ((c as u8 & 28) >> 2));

    let p2_magic = input.len() * 6
        + [16, 8, 64, 2, 1, 32]
            .into_iter()
            .position(|x: u8| magic & x > 0)
            .unwrap_or(5)
        - 5;

    assert_eq!(p2_magic, p2);

    println!("p2: {p2}");
}
