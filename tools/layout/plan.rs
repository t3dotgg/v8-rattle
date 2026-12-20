//! Chooses the order of a function's blocks, and the order of the functions, by how often each ran.

use crate::code::{COPY, Function, NUMBER, Next, TURNED};

/// A way from one block to another, and how often it was taken.
#[derive(Clone, Copy)]
pub struct Way {
    pub from: u32,
    pub to: u32,
    pub runs: u64,
    pub is_branch: bool,
}

/// The ways between a function's blocks. `runs` has a number for each block, and then one for each branch: how often it
/// didn't jump.
pub fn ways(function: &Function, runs: &[u64]) -> Vec<Way> {
    let count = function.blocks.len();
    let mut found: Vec<Way> = Vec::new();
    for (i, it) in function.blocks.iter().enumerate() {
        let (from, own) = (i as u32, runs[i]);
        match it.next {
            Next::Falls => found.push(Way { from, to: it.after, runs: own, is_branch: false }),
            Next::Jump(to) => found.push(Way { from, to, runs: own, is_branch: false }),
            Next::Branch(_, to) => {
                let other = runs[count + it.branches as usize].min(own);
                found.push(Way { from, to, runs: own - other, is_branch: true });
                found.push(Way { from, to: it.after, runs: other, is_branch: true });
            }
            Next::Stops if it.table > 0 => {
                // How often each row was taken isn't known, only how often its block ran.
                let mut targets = function.tables[it.table as usize - 1].1.clone();
                targets.sort_unstable();
                targets.dedup();
                let all: u64 = targets.iter().map(|it| runs[*it as usize].min(own)).sum();
                for to in targets {
                    let most = runs[to as usize].min(own);
                    let runs = if all > own { (most as u128 * own as u128 / all as u128) as u64 } else { most };
                    found.push(Way { from, to, runs, is_branch: true });
                }
            }
            Next::Stops => {}
        }
    }
    found.retain(|it| it.runs > 0);
    found
}

/// What a way is worth in some order of blocks, by the distance that it jumps (Newell and Pupyrev, "Improved basic block
/// reordering", and LLVM's CodeLayout.cpp).
fn worth(end: u64, start: u64, way: &Way) -> f64 {
    const FORWARD: f64 = 1024.0;
    const BACKWARD: f64 = 640.0;
    let share = if end == start {
        if way.is_branch { 1.0 } else { 1.05 }
    } else if end < start {
        0.1 * (1.0 - (start - end) as f64 / FORWARD).max(0.0)
    } else {
        0.1 * (1.0 - (end - start) as f64 / BACKWARD).max(0.0)
    };
    share * way.runs as f64
}

struct Chain {
    blocks: Vec<u32>,
    /// The ways that start or end in it, by their places in the list.
    ways: Vec<u32>,
    worth: f64,
    size: u64,
    runs: f64,
}

/// A chain that is longer is no longer cut to take another into its middle.
const LONGEST_CUT: usize = 128;

struct Search<'a> {
    ways: &'a [Way],
    sizes: &'a [u64],
    chains: Vec<Chain>,
    owner: Vec<u32>,
    /// Scratch: the place of each block in the order that is tried.
    places: Vec<u64>,
}

impl<'a> Search<'a> {
    /// What the ways within these blocks are worth, in this order. Ways to other chains count nothing.
    fn price(&mut self, parts: &[&[u32]], ways: &[&[u32]], one: u32, other: u32) -> f64 {
        let mut at = 0;
        for part in parts {
            for block in *part {
                self.places[*block as usize] = at;
                at += self.sizes[*block as usize];
            }
        }
        let mut sum = 0.0;
        for (k, list) in ways.iter().enumerate() {
            for number in *list {
                let way = &self.ways[*number as usize];
                let (from, to) = (self.owner[way.from as usize], self.owner[way.to as usize]);
                if (from != one && from != other) || (to != one && to != other) || (k == 1 && (from == one || to == one)) {
                    continue;
                }
                sum += worth(self.places[way.from as usize] + self.sizes[way.from as usize], self.places[way.to as usize], way);
            }
        }
        sum
    }

    /// The best order of two chains as one: how much it is worth more than both apart, where the first is cut, and how.
    fn best(&mut self, one: u32, other: u32) -> (f64, usize, u8) {
        let x = std::mem::take(&mut self.chains[one as usize].blocks);
        let y = std::mem::take(&mut self.chains[other as usize].blocks);
        let (first, second) = (
            std::mem::take(&mut self.chains[one as usize].ways),
            std::mem::take(&mut self.chains[other as usize].ways),
        );
        let apart = self.chains[one as usize].worth + self.chains[other as usize].worth;
        let has_entry = |list: &[u32]| list.first() == Some(&0);
        let mut best = (0.0, 0, 0);
        let ways: [&[u32]; 2] = [&first, &second];
        let mut consider = |this: &mut Self, parts: &[&[u32]], cut: usize, form: u8| {
            let begins = parts.iter().find(|it| !it.is_empty()).map_or(false, |it| has_entry(it));
            if (has_entry(&x) || has_entry(&y)) && !begins {
                return;
            }
            let gain = this.price(parts, &ways, one, other) - apart;
            if gain > best.0 + 1e-8 {
                best = (gain, cut, form);
            }
        };
        consider(self, &[&x, &y], x.len(), 0);
        if x.len() <= LONGEST_CUT {
            for cut in 1..x.len() {
                let (x1, x2) = x.split_at(cut);
                consider(self, &[x1, &y, x2], cut, 1);
                consider(self, &[&y, x2, x1], cut, 2);
                consider(self, &[x2, x1, &y], cut, 3);
            }
        }
        self.chains[one as usize].blocks = x;
        self.chains[other as usize].blocks = y;
        self.chains[one as usize].ways = first;
        self.chains[other as usize].ways = second;
        best
    }

    fn merge(&mut self, one: u32, other: u32, cut: usize, form: u8) {
        let x = std::mem::take(&mut self.chains[one as usize].blocks);
        let y = std::mem::take(&mut self.chains[other as usize].blocks);
        let (x1, x2) = x.split_at(cut);
        let parts: [&[u32]; 3] = match form {
            0 => [&x, &y, &[]],
            1 => [x1, &y, x2],
            2 => [&y, x2, x1],
            _ => [x2, x1, &y],
        };
        let blocks = parts.concat();
        for block in &y {
            self.owner[*block as usize] = one;
        }
        let mut ways = std::mem::take(&mut self.chains[one as usize].ways);
        ways.append(&mut std::mem::take(&mut self.chains[other as usize].ways));
        ways.sort_unstable();
        ways.dedup();
        let worth = self.price(&[&blocks], &[&ways], one, one);
        let (size, runs) = (self.chains[other as usize].size, self.chains[other as usize].runs);
        let own = &mut self.chains[one as usize];
        own.blocks = blocks;
        own.ways = ways;
        own.worth = worth;
        own.size += size;
        own.runs += runs;
    }
}

/// Orders the blocks for which `is_hot` holds, so that the ways that are taken most fall through or are short.
pub fn order_blocks(function: &Function, runs: &[u64], ways: &[Way], is_hot: &[bool]) -> Vec<u32> {
    let count = function.blocks.len();
    // A jump may go away or be added, so a block's size is a guess.
    let sizes: Vec<u64> = function.blocks.iter().map(|it| (it.end - it.start) as u64 + u64::from(it.next != Next::Falls) * 2).collect();
    let ways: Vec<Way> = ways.iter().copied().filter(|it| is_hot[it.from as usize] && is_hot[it.to as usize]).collect();
    let mut search = Search { ways: &ways, sizes: &sizes, chains: Vec::new(), owner: vec![u32::MAX; count], places: vec![0; count] };
    for i in 0..count {
        let (size, runs) = (sizes[i], runs[i] as f64);
        let blocks = if is_hot[i] { vec![i as u32] } else { Vec::new() };
        search.chains.push(Chain { blocks, ways: Vec::new(), worth: 0.0, size, runs });
        search.owner[i] = i as u32;
    }
    for (number, it) in ways.iter().enumerate() {
        search.chains[it.from as usize].ways.push(number as u32);
        if it.from != it.to {
            search.chains[it.to as usize].ways.push(number as u32);
        }
    }
    for i in 0..count {
        if is_hot[i] {
            let (blocks, own) = ([i as u32], search.chains[i].ways.clone());
            search.chains[i].worth = search.price(&[&blocks], &[&own], i as u32, i as u32);
        }
    }

    // The gain of each pair of chains with a way between them, in either order.
    let mut gains: Vec<(u32, u32, (f64, usize, u8))> = Vec::new();
    let mut pairs: Vec<(u32, u32)> = ways.iter().filter(|it| it.from != it.to).map(|it| (it.from.min(it.to), it.from.max(it.to))).collect();
    pairs.sort_unstable();
    pairs.dedup();
    for (one, other) in pairs {
        gains.push((one, other, search.best(one, other)));
        gains.push((other, one, search.best(other, one)));
    }
    loop {
        let mut best = (0.0, 0);
        for (i, it) in gains.iter().enumerate() {
            if it.2.0 > best.0 {
                best = (it.2.0, i);
            }
        }
        if best.0 <= 0.0 {
            break;
        }
        let (one, other, (_, cut, form)) = gains[best.1];
        search.merge(one, other, cut, form);
        let mut near = Vec::new();
        gains.retain(|it| {
            let touches = it.0 == one || it.1 == one || it.0 == other || it.1 == other;
            if touches {
                near.push(if it.0 == one || it.0 == other { it.1 } else { it.0 });
            }
            !touches
        });
        near.sort_unstable();
        near.dedup();
        for it in near {
            if it != one && it != other {
                gains.push((one, it, search.best(one, it)));
                gains.push((it, one, search.best(it, one)));
            }
        }
    }

    // The chain with the entry comes first, and then the densest.
    let mut rest: Vec<&Chain> = search.chains.iter().filter(|it| !it.blocks.is_empty()).collect();
    rest.sort_by(|a, b| {
        let key = |it: &Chain| (it.blocks[0] != 0, -it.runs / it.size.max(1) as f64);
        let (a, b) = (key(a), key(b));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    rest.iter().flat_map(|it| it.blocks.iter().copied()).collect()
}

/// Puts a copy of a few short blocks behind a block that would jump to them, up to `most` bytes for one jump, if that saves more than `often` jumps:
/// the end of a function, the test of a loop, or a way that leads back to the next block.
pub fn copy_tails(function: &Function, runs: &[u64], order: &[u32], is_hot: &[bool], most: u32, often: u64) -> Vec<u32> {
    let blocks = &function.blocks;
    // How often a branch jumps, and how often it doesn't.
    let turns = |number: u32| {
        let (own, falls) = (runs[number as usize], runs[blocks.len() + blocks[number as usize].branches as usize]);
        (own - falls.min(own), falls.min(own))
    };
    let mut left = runs[..blocks.len()].to_vec();
    let mut out = Vec::with_capacity(order.len());
    for (i, number) in order.iter().enumerate() {
        let next = order.get(i + 1).copied();
        let it = &blocks[*number as usize];
        let mut mark = 0;
        // Where it jumps in any case, and how often.
        let (mut to, runs_there) = match it.next {
            Next::Falls => (it.after, runs[*number as usize]),
            Next::Jump(to) => (to, runs[*number as usize]),
            Next::Branch(_, to) if next != Some(to) && next != Some(it.after) => {
                let (jumps, falls) = turns(*number);
                mark = if falls > jumps { TURNED } else { 0 };
                if falls > jumps { (to, jumps) } else { (it.after, falls) }
            }
            _ => (u32::MAX, 0),
        };
        out.push(number | mark);
        let (mut size, mut copies, mut saved) = (0, Vec::new(), 0);
        while to != u32::MAX && Some(to) != next {
            let it = &blocks[to as usize];
            size += it.end - it.start;
            if to == *number || !is_hot[to as usize] || it.table > 0 || size > most || copies.contains(&to) {
                (to, saved) = (u32::MAX, 0);
                break;
            }
            copies.push(to);
            match it.next {
                Next::Stops => (to, saved) = (u32::MAX, runs_there),
                Next::Falls => to = it.after,
                Next::Jump(other) => to = other,
                Next::Branch(_, other) => {
                    let (jumps, falls) = turns(to);
                    let is_next = next == Some(other) || next == Some(it.after);
                    // One of two jumps stays.
                    let rest = if is_next { 0 } else { (runs_there as u128 * jumps.min(falls) as u128 / (jumps + falls).max(1) as u128) as u64 };
                    if falls > jumps {
                        *copies.last_mut().unwrap() |= TURNED;
                    }
                    (to, saved) = (u32::MAX, runs_there - rest);
                }
            }
        }
        if Some(to) == next && !copies.is_empty() {
            saved = runs_there;
        }
        if saved > often {
            for it in &copies {
                left[(it & NUMBER) as usize] = left[(it & NUMBER) as usize].saturating_sub(runs_there);
                out.push(it | COPY);
            }
        }
    }
    // Where nearly all that came has a copy now, the first one lies apart, with the copies that are for it.
    let mut stays = true;
    out.retain(|it| {
        if it & COPY == 0 {
            let number = (it & NUMBER) as usize;
            stays = number == 0 || left[number] == runs[number] || left[number] > often;
        }
        stays
    });
    out
}

/// A function's hot part, for the order of functions.
pub struct Unit {
    pub size: u64,
    /// How many bytes of it ran.
    pub heat: f64,
    /// The units that call it, and how often.
    pub callers: Vec<(u32, u64)>,
}

/// Puts a function after the one that calls it most, while the group stays small and hot enough, and the hottest groups
/// first (Ottoni and Maher, "Optimizing function placement for large-scale data-center applications").
pub fn order_functions(units: &[Unit], largest: u64) -> Vec<u32> {
    const THINNEST: f64 = 8.0;
    let density = |heat: f64, size: u64| heat / size.max(1) as f64;
    let mut order: Vec<u32> = (0..units.len() as u32).collect();
    order.sort_by(|a, b| {
        let of = |it: &u32| density(units[*it as usize].heat, units[*it as usize].size);
        of(b).total_cmp(&of(a)).then(a.cmp(b))
    });
    let mut groups: Vec<(Vec<u32>, u64, f64)> = units.iter().enumerate().map(|(i, it)| (vec![i as u32], it.size, it.heat)).collect();
    let mut owner: Vec<u32> = (0..units.len() as u32).collect();
    for it in &order {
        let unit = &units[*it as usize];
        let all: u64 = unit.callers.iter().map(|it| it.1).sum();
        let Some((caller, calls)) = unit.callers.iter().copied().max_by_key(|it| (it.1, u32::MAX - it.0)) else {
            continue;
        };
        let (own, into) = (owner[*it as usize] as usize, owner[caller as usize] as usize);
        if own == into || caller == *it || calls * 10 < all {
            continue;
        }
        let (size, heat) = (groups[own].1 + groups[into].1, groups[own].2 + groups[into].2);
        if size > largest || density(groups[into].2, groups[into].1) > THINNEST * density(heat, size) {
            continue;
        }
        let moved = std::mem::take(&mut groups[own].0);
        for it in &moved {
            owner[*it as usize] = into as u32;
        }
        groups[into].0.extend_from_slice(&moved);
        (groups[into].1, groups[into].2) = (size, heat);
    }
    groups.retain(|it| !it.0.is_empty());
    groups.sort_by(|a, b| density(b.2, b.1).total_cmp(&density(a.2, a.1)).then(a.0[0].cmp(&b.0[0])));
    groups.iter().flat_map(|it| it.0.iter().copied()).collect()
}
