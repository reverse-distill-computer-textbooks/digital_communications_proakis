//! Decode a synthetic two-tap baseband line; initial previous symbol is 0.
type ResultPath = (i64, Vec<i64>);

fn decode(y: &[i64], h: [i64; 2]) -> ResultPath {
    let mut states = vec![(0, (0, vec![]))];
    for &sample in y {
        states = [-1, 1].iter().map(|&bit| {
            let best = states.iter().map(|(prev, (cost, path))| {
                let mut candidate = path.clone();
                candidate.push(bit);
                let residual = sample - h[0]*bit - h[1]*prev;
                (cost + residual*residual, candidate)
            }).min().unwrap();
            (bit, best)
        }).collect();
    }
    states.into_iter().map(|(_,x)| x).min().unwrap()
}

fn reference(y: &[i64], h: [i64; 2]) -> ResultPath {
    (0..1usize << y.len()).map(|mask| {
        let path: Vec<i64> = (0..y.len()).map(|i| if mask & (1<<i) != 0 {1} else {-1}).collect();
        let emitted = path.iter().zip(std::iter::once(&0).chain(path.iter()))
            .map(|(&bit,&prev)| h[0]*bit + h[1]*prev);
        let cost = y.iter().zip(emitted).map(|(s,e)| (s-e).pow(2)).sum();
        (cost,path)
    }).min().unwrap()
}

fn main() {
    let mut cases = 0;
    for a in -2..=2 {
        for b in -2..=2 {
            for n in 0..=4 {
                for mut index in 0..5usize.pow(n) {
                    let y: Vec<i64> = (0..n).map(|_| {
                        let value = (index % 5) as i64 - 2;
                        index /= 5;
                        value
                    }).collect();
                    assert_eq!(decode(&y,[a,b]),reference(&y,[a,b]));
                    cases += 1;
                }
            }
        }
    }
    let y = [1,1,-1];
    assert_eq!(decode(&y,[1,2]),(0,vec![1,-1,1]));
    assert_ne!(y.map(|s| if s>=0 {1} else {-1}), [1,-1,1]);
    println!("cases={cases}; fixture cost=0 path=[1, -1, 1]");
}
