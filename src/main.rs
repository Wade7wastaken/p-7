use std::{collections::HashMap, hint::black_box, time::Instant};

use rand::{rng, rngs::ThreadRng, seq::SliceRandom};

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
struct SuitCounter {
    suit1: u8,
    suit2: u8,
    suit3: u8,
    suit4: u8,
}

impl SuitCounter {
    fn new() -> Self {
        Self {
            suit1: 0,
            suit2: 0,
            suit3: 0,
            suit4: 0,
        }
    }

    fn get(&self, suit: u8) -> u8 {
        match suit {
            1 => self.suit1,
            2 => self.suit2,
            3 => self.suit3,
            4 => self.suit4,
            _ => unreachable!("Invalid suit"),
        }
    }

    fn count(&mut self, c: Card) {
        match c.suit {
            1 => self.suit1 += 1,
            2 => self.suit2 += 1,
            3 => self.suit3 += 1,
            4 => self.suit4 += 1,
            _ => unreachable!("Invalid suit"),
        }
    }

    fn max(&self) -> u8 {
        self.suit1.max(self.suit2).max(self.suit3).max(self.suit4)
    }

    fn max_suit(&self) -> u8 {
        [
            (1, self.suit1),
            (2, self.suit2),
            (3, self.suit3),
            (4, self.suit4),
        ]
        .into_iter()
        .max_by_key(|x| x.1)
        .unwrap()
        .0
    }
}

struct Hand([Card; 7]);

impl Hand {
    fn new(mut cards: [Card; 7]) -> Self {
        cards.sort();
        Self(cards)
    }

    fn classify(&self) -> HandType {
        let mut total_suits = SuitCounter::new();
        for c in self.0 {
            total_suits.count(c);
        }
        let mut total_suits_arr = [
            total_suits.suit1,
            total_suits.suit2,
            total_suits.suit3,
            total_suits.suit4,
        ];

        total_suits_arr.sort_by(|a, b| b.cmp(a));

        let mut prev = self.0[0];
        let mut in_a_row = 1u8;
        let mut max_in_a_row = 1;
        let mut is_max_straight = false;

        let mut suits = SuitCounter::new();
        suits.count(prev);
        let mut max_suits = suits.clone();

        for c in self.0[1..].iter() {
            if c.rank - prev.rank == 1 {
                in_a_row += 1;
                suits.count(*c);
                if in_a_row >= max_in_a_row {
                    max_in_a_row = in_a_row;
                    max_suits = suits.clone();
                }
            } else {
                in_a_row = 1;
                suits = SuitCounter::new();
                suits.count(*c);
            }
            prev = *c;
        }
        // allow high aces
        if prev.rank == 13 && self.0[0].rank == 1 {
            max_in_a_row += 1;
            max_suits.count(self.0[0]);
            is_max_straight = true;
        }
        let suited_in_straight = max_suits.max();
        let total_of_straight_suit = total_suits.get(max_suits.max_suit());
        // let max_suit = dbg!(max_suits).max();

        // dbg!(max_suit);
        // dbg!(max_in_a_row);
        // dbg!(is_max_straight);

        let mut ranks = [0; 13];

        for c in self.0 {
            ranks[c.rank as usize - 1] += 1;
        }

        ranks.sort_by(|a, b| b.cmp(a));

        match (
            max_in_a_row,
            is_max_straight,
            suited_in_straight,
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
        let cards = (1..=4)
            .flat_map(|suit| (1..=13).map(move |rank| Card::new(suit, rank)))
            .collect::<Vec<_>>();
        Self {
            cards: cards.try_into().expect("Invalid deck size"),
            rng: rng(),
        }
    }

    fn deal(&mut self) -> Hand {
        self.cards.shuffle(&mut self.rng);
        Hand(self.cards[0..7].try_into().expect("Invalid hand size"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
enum HandType {
    HighCard,

    // 5 + 2 Kickers
    Pair,          // 2
    TwoPair,       // 2-2
    Trips,         // 3
    Straight,      // 5 in a row
    Flush,         // 5 suited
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

fn main() {
    // let hand = Hand::new([
    //     Card::new(1, 8),
    //     Card::new(2, 9),
    //     Card::new(3, 10),
    //     Card::new(4, 11),
    //     Card::new(1, 12),
    //     Card::new(2, 13),
    //     Card::new(3, 1),
    // ]);

    // println!("{:?}", hand.classify());

    let mut deck = Deck::new();
    let mut start = Instant::now();
    let mut i = 1;

    let mut hits: HashMap<HandType, usize> = HashMap::new();
    let mut total = 0usize;

    loop {
        let hand_type = deck.deal().classify();
        *hits.entry(hand_type).or_default() += 1;
        total += 1;
        if i >= 1000000 {
            let mut x = hits
                .iter()
                .map(|(typ, freq)| (*typ, *freq))
                .collect::<Vec<_>>();
            x.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            for n in x {
                println!(
                    "{:?}: {}             {:.6}",
                    n.0,
                    n.1,
                    (n.1 as f64 / total as f64) * 100.0
                );
            }
            let now = start.elapsed().as_secs_f64();
            start = Instant::now();
            println!(
                "processed {total} hands at {} hands per second",
                (i as f64 / now) as usize
            );
            println!();
            println!();
            i = 0;
        }
        i += 1;
    }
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
*/
