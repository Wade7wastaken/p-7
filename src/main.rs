use std::{sync::Mutex, time::Instant};

use rand::{rng, rngs::ThreadRng, seq::SliceRandom};

use rayon::prelude::*;
use rustc_hash::FxHashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Card {
    suit: u8,
    rank: u8,
}

impl Ord for Card {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.rank.cmp(&other.rank)
    }
}

impl PartialOrd for Card {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Card {
    fn new(suit: u8, rank: u8) -> Self {
        Self { suit, rank }
    }
}

#[derive(Debug, Clone)]
struct SuitCounter([u8; 4]);

impl SuitCounter {
    fn new() -> Self {
        Self([0; 4])
    }

    fn get(&self, suit: u8) -> u8 {
        self.0[suit as usize]
    }

    fn count(&mut self, suit: u8) {
        self.0[suit as usize] += 1;
    }

    // (suit, count)
    fn max(&self) -> (u8, u8) {
        let (suit, count) = self.0.into_iter().enumerate().max_by_key(|x| x.1).unwrap();
        (suit as u8, count)
    }
}

#[derive(Debug)]
struct Hand([Card; 7]);

impl Hand {
    fn new(mut cards: [Card; 7]) -> Self {
        cards.sort();
        Self(cards)
    }

    fn classify(&self) -> HandType {
        let mut total_suits = SuitCounter::new();
        for c in self.0 {
            total_suits.count(c.suit);
        }

        let mut prev = self.0[0];
        let mut in_a_row = 1u8;
        let mut max_in_a_row = 1;
        let mut is_max_straight = false;

        let mut suits = SuitCounter::new();
        suits.count(prev.suit);
        let mut max_suits = suits.clone();

        for c in self.0[1..].iter() {
            if c.rank - prev.rank == 1 {
                in_a_row += 1;
                suits.count(c.suit);
                if in_a_row >= max_in_a_row {
                    max_in_a_row = in_a_row;
                    max_suits = suits.clone();
                }
            } else {
                in_a_row = 1;
                suits = SuitCounter::new();
                suits.count(c.suit);
            }
            prev = *c;
        }
        // allow high aces
        if in_a_row >= 4 && prev.rank == 12 && self.0[0].rank == 0 {
            max_in_a_row += 1;
            max_suits.count(self.0[0].suit);
            is_max_straight = true;
        }
        let (suit_of_straight, num_suited_in_straight) = max_suits.max();
        let total_of_straight_suit = total_suits.get(suit_of_straight);

        let mut total_suits_arr = total_suits.0;
        total_suits_arr.sort_by(|a, b| b.cmp(a));

        let mut ranks = [0; 13];

        for c in self.0 {
            ranks[c.rank as usize] += 1;
        }

        ranks.sort_by(|a, b| b.cmp(a));

        match (
            max_in_a_row,
            is_max_straight,
            num_suited_in_straight,
            total_of_straight_suit,
            ranks,
            total_suits_arr,
        ) {
            (7, true, 7, 7, _, _) => HandType::RoyalStraightestFlood,
            (7, _, 7, 7, _, _) => HandType::StraightestFlood,
            (7, _, 6, 6, _, _) => HandType::StraightestFlow,
            (7, _, 5, 5, _, _) => HandType::StraightestFlush,
            (6, _, 6, 7, _, _) => HandType::StraighterFlood,
            (5, _, 5, 7, _, _) => HandType::StraightFlood,
            (_, _, _, _, _, [7, ..]) => HandType::Flood,
            (7, _, _, _, _, _) => HandType::Straightest,
            (_, _, _, _, [4, 3, ..], _) => HandType::FullestHouse,
            (_, _, _, _, [3, 2, 2, ..], _) => HandType::ThirdWheel,

            (6, true, 6, 6, _, _) => HandType::RoyalStraighterFlow,
            (6, _, 6, 6, _, _) => HandType::StraighterFlow,
            (6, _, 5, 5, _, _) => HandType::StraighterFlush,
            (5, _, 5, 6, _, _) => HandType::StraightFlow,
            (_, _, _, _, [4, 2, ..], _) => HandType::FullerHouse,
            (_, _, _, _, _, [6, ..]) => HandType::Flow,
            (6, _, _, _, _, _) => HandType::Straighter,
            (_, _, _, _, [3, 3, ..], _) => HandType::DoubleTrips,
            (_, _, _, _, [2, 2, 2, ..], _) => HandType::ThreePair,

            (5, true, 5, 5, _, _) => HandType::RoyalFlush,
            (5, _, 5, 5, _, _) => HandType::StraightFlush,
            (_, _, _, _, [4, ..], _) => HandType::Quads,
            (_, _, _, _, [3, 2, ..], _) => HandType::FullHouse,
            (5, _, _, _, _, _) => HandType::Straight,
            (_, _, _, _, _, [5, ..]) => HandType::Flush,
            (_, _, _, _, [3, ..], _) => HandType::Trips,
            (_, _, _, _, [2, 2, ..], _) => HandType::TwoPair,
            (_, _, _, _, [2, ..], _) => HandType::Pair,

            _ => HandType::HighCard,
        }
    }
}

#[derive(Debug)]
struct Deck {
    cards: [Card; 52],
    rng: ThreadRng,
}

impl Deck {
    fn new() -> Self {
        let cards = (0..4)
            .flat_map(|suit| (0..13).map(move |rank| Card::new(suit, rank)))
            .collect::<Vec<_>>();
        Self {
            cards: cards.try_into().expect("Invalid deck size"),
            rng: rng(),
        }
    }

    fn deal(&mut self) -> Hand {
        self.cards.shuffle(&mut self.rng);
        Hand::new(self.cards[0..7].try_into().expect("Invalid hand size"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum HandType {
    HighCard,

    // 5 + 2 Kickers
    Pair,          // 2
    TwoPair,       // 2-2
    Trips,         // 3
    Straight,      // 5 in a row
    Flush,         // 5 suited
    FullHouse,     // 3-2
    Quads,         // 4
    StraightFlush, // 5 in a row, 5 suited
    RoyalFlush,    // T J Q K A, 5 suited

    // 6 + Kicker
    ThreePair,           // 2-2-2
    DoubleTrips,         // 3-3
    Straighter,          // 6 in a row
    Flow,                // 6 suited
    FullerHouse,         // 4-2
    StraightFlow,        // 5 in a row, 6 suited
    StraighterFlush,     // 6 in a row, 5 suited
    StraighterFlow,      // 6 in a row, 6 suited
    RoyalStraighterFlow, // 9 T J Q K A, 6 suited

    // 7
    ThirdWheel,       // 2-2-3
    FullestHouse,     // 4-3
    Straightest,      // 7 in a row
    Flood,            // 7 suited
    StraightFlood,    // 5 in a row, 7 suited
    StraighterFlood,  // 6 in a row, 7 suited
    StraightestFlush, // 7 in a row, 5 suited
    StraightestFlow,  // 7 in a row, 6 suited
    StraightestFlood, // 7 in a row, 7 suited
    RoyalStraightestFlood, // 8 9 T J Q K A, 7 suited

                      // StraightPair,          // 5 in a row + 2
                      // FlushPair,             // 5 suited + 2
                      // StraightFlushPair,     // 5 in a row, 5 suited + pair
                      // RoyalFlushPair,        // T J Q K A, 5 suited + 2
}

impl std::fmt::Display for HandType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HighCard => write!(f, "High Card"),
            Self::Pair => write!(f, "Pair"),
            Self::TwoPair => write!(f, "Two Pair"),
            Self::Trips => write!(f, "Trips"),
            Self::Straight => write!(f, "Straight"),
            Self::Flush => write!(f, "Flush"),
            Self::FullHouse => write!(f, "Full House"),
            Self::Quads => write!(f, "Quads"),
            Self::StraightFlush => write!(f, "Straight Flush"),
            Self::RoyalFlush => write!(f, "Royal Flush"),
            Self::ThreePair => write!(f, "Three Pair"),
            Self::DoubleTrips => write!(f, "Double Trips"),
            Self::Straighter => write!(f, "Straighter"),
            Self::Flow => write!(f, "Flow"),
            Self::FullerHouse => write!(f, "Fuller House"),
            Self::StraightFlow => write!(f, "Straight Flow"),
            Self::StraighterFlush => write!(f, "Straighter Flush"),
            Self::StraighterFlow => write!(f, "Straighter Flow"),
            Self::RoyalStraighterFlow => write!(f, "Royal Flow"),
            Self::ThirdWheel => write!(f, "Third Wheel"),
            Self::FullestHouse => write!(f, "Fullest House"),
            Self::Straightest => write!(f, "Straightest"),
            Self::Flood => write!(f, "Flood"),
            Self::StraightFlood => write!(f, "Straight Flood"),
            Self::StraighterFlood => write!(f, "Straighter Flood"),
            Self::StraightestFlush => write!(f, "Straightest Flush"),
            Self::StraightestFlow => write!(f, "Straightest Flow"),
            Self::StraightestFlood => write!(f, "Straightest Flood"),
            Self::RoyalStraightestFlood => write!(f, "Royal Flood"),
        }
    }
}

struct Stats {
    hits: FxHashMap<HandType, usize>,
    total: usize,
    start: Instant,
}

fn main() {
    const HANDS_PER_JOB: usize = 10_000_000;

    let stats = Mutex::new(Stats {
        hits: FxHashMap::default(),
        total: 0,
        start: Instant::now(),
    });

    (0..)
        .par_bridge()
        .map(|_| {
            let mut hits: FxHashMap<HandType, usize> = FxHashMap::default();

            let mut deck = Deck::new();

            for _ in 0..HANDS_PER_JOB {
                let hand = deck.deal();
                let hand_type = hand.classify();
                *hits.entry(hand_type).or_default() += 1;
            }
            hits
        })
        .for_each(|result| {
            let mut lock = stats.lock().unwrap();
            lock.total += HANDS_PER_JOB;
            let total = lock.total;
            let start = lock.start;
            for (k, v) in result {
                *lock.hits.entry(k).or_default() += v;
            }
            let mut x = lock
                .hits
                .iter()
                .map(|(typ, freq)| (*typ, *freq))
                .collect::<Vec<_>>();
            drop(lock);
            x.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            for n in x {
                println!(
                    "{:?}: {}             {:.6}",
                    n.0,
                    n.1,
                    (n.1 as f64 / total as f64) * 100.0
                );
                // println!("{}\t{}", n.0, n.1 as f64 / total as f64);
            }
            println!(
                "processed {} hands at {} hands per second",
                total,
                (total as f64 / start.elapsed().as_secs_f64()) as usize
            );
            println!();
        });
}

/*

FullestHouse: 0.0005
FullerHouse: 0.0307
DoubleTrips: 0.0411
ThirdWheel: 0.0925
Quads: 0.1365
ThreePair: 1.8481
Trips: 7.3913
HighCard: 21.0136
TwoPair: 22.1603
Pair: 47.2855
processed 106000000 hands at 4623808 hands per second


Straightest: 42             0.000028
FullestHouse: 675             0.000453
Straighter: 683             0.000458
Straight: 13329             0.008946
FullerHouse: 45831             0.030759
DoubleTrips: 61377             0.041193
ThirdWheel: 137875             0.092534
Quads: 203899             0.136845
ThreePair: 2750810             1.846181
Trips: 11005520             7.386255
HighCard: 31309837             21.013313
TwoPair: 33014594             22.157446
Pair: 70455528             47.285589
processed 149000000 hands at 4558045 hands per second

StraightestFlow: 1             0.000000
RoyalStraighterFlow: 1             0.000000
StraightFlood: 2             0.000000
StraightestFlush: 4             0.000001
StraighterFlow: 5             0.000001
RoyalFlush: 23             0.000005
StraighterFlush: 39             0.000008
StraightFlow: 55             0.000011
Straightest: 102             0.000020
StraightFlush: 108             0.000021
FullestHouse: 2276             0.000451
Straighter: 2381             0.000471
Flood: 25891             0.005127
Straight: 45240             0.008958
FullerHouse: 156424             0.030975
DoubleTrips: 206717             0.040934
ThirdWheel: 467187             0.092512
Quads: 690590             0.136750
Flow: 1011144             0.200227
ThreePair: 9326987             1.846928
Flush: 14397989             2.851087
Trips: 37020795             7.330850
HighCard: 100629180             19.926570
TwoPair: 110195362             21.820864
Pair: 230821497             45.707227
processed 505000000 hands at 3397560 hands per second

RoyalStraighterFlow: 1             0.000000
StraightestFlood: 1             0.000000
StraighterFlood: 3             0.000000
StraightestFlow: 7             0.000000
StraighterFlow: 14             0.000000
StraightFlood: 25             0.000001
StraightestFlush: 25             0.000001
RoyalFlush: 131             0.000004
StraighterFlush: 209             0.000006
StraightFlow: 336             0.000010
StraightFlush: 666             0.000020
Straightest: 689             0.000021
FullestHouse: 15093             0.000463
Straighter: 15438             0.000474
Flood: 167491             0.005138
Straight: 290955             0.008925
FullerHouse: 1002430             0.030749
DoubleTrips: 1339862             0.041100
ThirdWheel: 3011757             0.092385
Quads: 4461550             0.136857
Flow: 6525105             0.200157
ThreePair: 60209777             1.846926
Flush: 92938057             2.850861
Trips: 238971252             7.330407
HighCard: 649653717             19.928028
TwoPair: 711235324             21.817034
Pair: 1490160085             45.710432
processed 3260000000 hands at 34456988 hands per second

RoyalStraightestFlood: 39             0.000006
StraightestFlood: 124             0.000020
StraighterFlood: 1030             0.000166
RoyalStraighterFlow: 1450             0.000234
StraighterFlow: 2636             0.000425
FullestHouse: 2887             0.000466
StraightestFlow: 3449             0.000556
StraightFlood: 3663             0.000591
Flood: 26735             0.004312
RoyalFlush: 27963             0.004510
StraightestFlush: 30283             0.004884
StraightFlow: 32827             0.005295
StraightFlush: 35650             0.005750
StraighterFlush: 69501             0.011210
FullerHouse: 191271             0.030850
DoubleTrips: 254396             0.041032
ThirdWheel: 572405             0.092323
Straightest: 649845             0.104814
Quads: 848817             0.136906
Flow: 1200999             0.193710
Straighter: 4858573             0.783641
ThreePair: 11449126             1.846633
Flush: 16482342             2.658442
Straight: 22916406             3.696195
Trips: 45326077             7.310658
HighCard: 104284427             16.820069
TwoPair: 135106098             21.791306
Pair: 275620981             44.454997
processed 620000000 hands at 25444661 hands per second


RoyalStraightestFlood: 133             0.000003
StraightestFlood: 842             0.000021
RoyalStraighterFlow: 2551             0.000063
StraighterFlood: 5731             0.000140
StraighterFlow: 17942             0.000440
FullestHouse: 18912             0.000464
StraightFlood: 19751             0.000484
StraightestFlow: 20433             0.000501
RoyalFlush: 34680             0.000850
StraightFlow: 167180             0.004098
Flood: 182947             0.004484
StraightestFlush: 184646             0.004526
StraightFlush: 248495             0.006091
StraighterFlush: 366054             0.008972
FullerHouse: 1254712             0.030753
DoubleTrips: 1674211             0.041035
ThirdWheel: 3767099             0.092331
Straightest: 3791044             0.092918
Quads: 5581894             0.136811
Flow: 7951752             0.194896
Straighter: 26361971             0.646127
ThreePair: 75346085             1.846718
FullHouse: 100497797             2.463181
Flush: 110013488             2.696409
Straight: 119703040             2.933898
Trips: 197977132             4.852381
HighCard: 710413682             17.412100
TwoPair: 889482047             21.801031
Pair: 1824913749             44.728278
processed 4080000000 hands at 27389058 hands per second

RoyalStraightestFlood: 137             0.000003
StraightestFlood: 801             0.000019
RoyalStraighterFlow: 2556             0.000061
StraighterFlood: 5946             0.000143
StraighterFlow: 18218             0.000438
FullestHouse: 19450             0.000468
StraightFlood: 20307             0.000488
StraightestFlow: 21127             0.000508
RoyalFlush: 35195             0.000846
StraightFlow: 170154             0.004090
Flood: 186641             0.004487
StraightestFlush: 188801             0.004538
StraightFlush: 254179             0.006110
StraighterFlush: 373263             0.008973
FullerHouse: 1283147             0.030845
DoubleTrips: 1709614             0.041096
ThirdWheel: 3840385             0.092317
Straightest: 3865943             0.092931
Quads: 5690233             0.136784
Flow: 8107755             0.194898
Straighter: 26877668             0.646098
ThreePair: 76845600             1.847250
FullHouse: 102444440             2.462607
Flush: 112165394             2.696284
Straight: 122051540             2.933931
Trips: 201875130             4.852768
HighCard: 724349963             17.412259
TwoPair: 906947620             21.801625
Pair: 1860648793             44.727134
processed 4160000000 hands at 27647602 hands per second

*/
