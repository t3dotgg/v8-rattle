//! Lets a function that is called run over those parts of the caller's frame that the caller needs no more.
//!
//! A frame has room for all that any way through the function needs: objects of all branches, spilled values, words for functions that take them on the stack. Where C++ calls itself,
//! that counts once for each turn, though most of it is for other branches. So for a call that may come back to its function, what isn't needed any more, or not yet, lies at the bottom
//! of the frame, and `rsp` goes up over it as long as the call runs.
//!
//! The code itself says most of what is needed. A word whose address nobody takes is, if some way from the call reads it before it writes it. An object whose address is taken is, if
//! some way to the call has touched it, since then somebody may have a pointer to it. But not if its scope has ended by then: that the compiler knows (tools/frames/taken.rs), and it
//! may have given the same place to another object of the source.
//!
//! What no call of the function needs doesn't have to be in the frame at all: up to 128 bytes of that lie below `rsp`.

use crate::code::{Change, Function, length, study};
use crate::frame::{Base, Effect, Map, Refusal, effects, lowers, math, reach, states, successors, units, walk, with_distance};
use crate::object::{DESCRIPTOR, Definition, FUNCTION};
use crate::polish::{Kind, NONE, RSP, read};
use std::collections::{BTreeMap, HashMap, HashSet};

const RBP: u8 = 5;
/// How many bytes a call has to win, for two instructions more.
const LEAST: i32 = 32;
/// A function that comes back to itself through a table of virtual functions does so in at most so many calls. Longer circles are most often none: the tables of all classes count as one here.
const CALLS: usize = 4;
/// The kernel leaves this much below `rsp` alone when it runs the handler of a signal.
const SAFE: i32 = 128;

/// One for each unit of 8 bytes.
pub type Bits = Vec<u64>;

pub fn set(bits: &mut Bits, range: (usize, usize), is_on: bool) {
    for i in range.0..range.1 {
        if is_on { bits[i / 64] |= 1 << (i % 64) } else { bits[i / 64] &= !(1 << (i % 64)) }
    }
}

pub fn has(bits: &Bits, i: usize) -> bool {
    bits[i / 64] >> (i % 64) & 1 != 0
}

fn join(to: &mut Bits, from: &Bits) -> bool {
    let mut is_new = false;
    for (to, from) in to.iter_mut().zip(from) {
        is_new |= *from & !*to != 0;
        *to |= *from;
    }
    is_new
}

/// Finds out what is needed as long as these calls run.
pub fn find_needed(function: &Function, map: &Map, calls: &mut [Call], all: &[Vec<Effect>], shared: &[(usize, usize)]) {
    let count = map.units();
    let (words, blocks) = (count / 64 + 1, function.blocks.len());
    let empty: Bits = vec![0; words];
    let mut is_shared = empty.clone();
    shared.iter().for_each(|it| set(&mut is_shared, *it, true));
    let touch = |bits: &mut Bits, it: &Effect| {
        for range in it.taken.iter().chain(&[it.reads, it.writes, it.touches]) {
            set(bits, *range, true);
        }
    };
    let mut touched: Vec<Option<Bits>> = vec![None; blocks];
    touched[0] = Some(empty.clone());
    let mut open = vec![0usize];
    while let Some(block) = open.pop() {
        let mut bits = touched[block].clone().unwrap();
        all[block].iter().for_each(|it| touch(&mut bits, it));
        for next in successors(function, block) {
            let is_new = match &mut touched[next as usize] {
                Some(old) => join(old, &bits),
                old => {
                    *old = Some(bits.clone());
                    true
                }
            };
            if is_new {
                open.push(next as usize);
            }
        }
    }
    let mut before = vec![Vec::new(); blocks];
    for block in 0..blocks {
        successors(function, block).iter().for_each(|it| before[*it as usize].push(block));
    }
    let back = |bits: &mut Bits, it: &Effect| {
        set(bits, it.writes, false);
        set(bits, it.reads, true);
    };
    let mut read_later = vec![empty.clone(); blocks];
    let at_end = |read_later: &[Bits], block: usize| {
        let mut bits = empty.clone();
        for next in successors(function, block) {
            join(&mut bits, &read_later[next as usize]);
        }
        bits
    };
    let mut open: Vec<usize> = (0..blocks).collect();
    while let Some(block) = open.pop() {
        let mut bits = at_end(&read_later, block);
        all[block].iter().rev().for_each(|it| back(&mut bits, it));
        if join(&mut read_later[block], &bits) {
            open.extend(&before[block]);
        }
    }
    for it in calls {
        let Some(touched) = &touched[it.block] else { continue };
        let mut after = at_end(&read_later, it.block);
        all[it.block].iter().rev().take_while(|effect| effect.at > it.at).for_each(|effect| back(&mut after, effect));
        let mut before = touched.clone();
        // The call may read a word of the frame itself, for where it goes.
        all[it.block].iter().take_while(|effect| effect.at <= it.at).for_each(|effect| touch(&mut before, effect));
        // A pointer to an object may live on, but not beyond its scope.
        let mut in_scope = is_shared.clone();
        if let Some(from) = map.free_from(it.callee) {
            set(&mut in_scope, ((from + map.size).max(0) as usize / 8, count), false);
        }
        it.needed = (0..words).map(|i| before[i] & in_scope[i] | after[i] & !in_scope[i]).collect();
    }
}

/// The number of the group that each belongs to: all in a group lead to each other.
fn groups(to: &[Vec<u32>]) -> Vec<u32> {
    let count = to.len();
    let (mut number, mut low, mut group) = (vec![0u32; count], vec![0u32; count], vec![u32::MAX; count]);
    let (mut next, mut groups, mut stack) = (1, 0, Vec::new());
    for root in 0..count {
        if number[root] != 0 {
            continue;
        }
        let mut open = vec![(root, 0usize)];
        while let Some((v, edge)) = open.last_mut().map(|it| (it.0, { it.1 += 1; it.1 - 1 })) {
            if edge == 0 {
                (number[v], low[v]) = (next, next);
                next += 1;
                stack.push(v);
            }
            if let Some(w) = to[v].get(edge).map(|it| *it as usize) {
                if number[w] == 0 {
                    open.push((w, 0));
                } else if group[w] == u32::MAX {
                    low[v] = low[v].min(number[w]);
                }
                continue;
            }
            open.pop();
            if let Some((above, _)) = open.last() {
                low[*above] = low[*above].min(low[v]);
            }
            if low[v] == number[v] {
                while let Some(w) = stack.pop() {
                    group[w] = groups;
                    if w == v {
                        break;
                    }
                }
                groups += 1;
            }
        }
    }
    group
}

/// Who calls whom. A place in the tables of virtual functions is a node, too: a call through a table leads there, and from there to each function that some table has in this place.
struct Graph {
    to: Vec<Vec<u32>>,
    from: Vec<Vec<u32>>,
    /// So many are functions, and come first.
    functions: usize,
}

impl Graph {
    /// All from which so many calls lead to this one. And how likely that is for each, if every call of a function is as likely as the others, and every function that has a place in some table.
    fn before(&self, node: u32, calls: usize) -> HashMap<u32, f64> {
        let (mut found, mut open) = (HashMap::from([(node, 1.0)]), vec![node]);
        for step in 0..=calls {
            let mut sums: BTreeMap<u32, f64> = BTreeMap::new();
            let mut add = |sums: &mut BTreeMap<u32, f64>, it: u32, share: f64| {
                for from in self.from[it as usize].iter().filter(|from| !found.contains_key(from)) {
                    *sums.entry(*from).or_default() += share / self.to[*from as usize].len() as f64;
                }
            };
            open.iter().for_each(|it| add(&mut sums, *it, found[it]));
            // From a table's place on it is still the same call.
            let places: Vec<(u32, f64)> = sums.range(self.functions as u32..).map(|it| (*it.0, *it.1)).collect();
            places.iter().for_each(|it| add(&mut sums, it.0, it.1));
            found.extend(places);
            open = if step < calls { sums.range(..self.functions as u32).map(|it| *it.0).collect() } else { Vec::new() };
            found.extend(open.iter().map(|it| (*it, sums[it])));
        }
        found
    }
}

/// Through which place in a table of virtual functions the call or the jump at `until` goes. r10 has the descriptor of what is called then, and that comes from the table.
fn place_in_table(function: &Function, block: usize, until: u32) -> Option<i32> {
    const R10: u8 = 10;
    let (mut at, mut place) = (function.blocks[block].start, None);
    while at < until {
        let end = at + length(&function.code, at as usize) as u32;
        let it = read(&function.code, at, end);
        if it.kind == Kind::Call || it.to == R10 {
            place = it.memory.filter(|from| it.kind == Kind::Move && it.width == 8 && !from.is_static && from.index == NONE && from.base != RSP).map(|it| it.offset);
        }
        at = end;
    }
    place
}

/// Which functions come back to themselves.
pub struct Circles {
    graph: Graph,
    /// The number of each function, and of each place in the tables.
    functions: HashMap<u64, u32>,
    places: HashMap<i32, u32>,
    /// All that lead to each other by direct calls have the same number here.
    group: Vec<u32>,
    /// How many words each of them takes on the stack. Those that aren't here may take any number.
    words: HashMap<u64, usize>,
    /// What is to be done with them: `rsp` goes up at their calls, and last calls become jumps (last.rs).
    pub are_lifted: bool,
    pub are_jumps: bool,
}

/// How many words it takes from its caller below the return address, if it only reads and writes them itself.
fn words_of(it: &Definition) -> Option<usize> {
    let (code, relocations) = it.code.as_ref()?;
    let mut function = study(code, relocations)?;
    function.drop_tests(u32::MAX);
    if function.calls_itself_inside() {
        return None;
    }
    let states = states(&function).ok()?;
    let mut end = 8;
    walk(&function, &states, |at, next, it, before, _| {
        let Some(memory) = it.memory.filter(|it| it.base == RSP || it.base == RBP && before.base != Base::Other) else { return Ok(()) };
        let base = match before.base {
            _ if memory.base == RSP => -before.depth,
            Base::At(place) => place,
            _ => return Err(Refusal::Base),
        };
        let place = base + memory.offset;
        if place >= 8 {
            if it.kind == Kind::Address || memory.index != NONE {
                return Err(Refusal::Used);
            }
            let bytes = if matches!(it.kind, Kind::Vector | Kind::Other) { reach(&function.code[at as usize..next as usize], it)?.0 } else { it.width as i32 };
            end = end.max(place + bytes);
        }
        Ok(())
    })
    .ok()?;
    Some((end as usize).div_ceil(8) - 1)
}

/// The functions in a table of virtual functions, with their places in it. A class with more than one base has more than one table, one behind the other, and each starts with two words
/// that are no pointers: how far away the object starts, and nothing.
fn functions_in_tables(it: &Definition) -> Vec<(i32, u64)> {
    const HEAD: usize = 16;
    let (mut found, mut start, mut end) = (Vec::new(), 0, 0);
    for (place, target) in it.pointers.iter().filter(|it| it.1.kind == DESCRIPTOR) {
        if place - end >= HEAD {
            start = *place;
        }
        end = place + 8;
        if start > 0 {
            found.push(((place - start) as i32, target.id));
        }
    }
    if it.pointers.first().is_some_and(|it| it.0 == HEAD) { found } else { Vec::new() }
}

pub struct Call {
    pub at: u32,
    pub block: usize,
    /// The function's id, 0 if it goes through a pointer, or `NATIVE`.
    callee: u64,
    /// How many words it hands over on the stack, if that is known.
    pub words: Option<usize>,
    /// How likely it comes back to the function that it is in, or 0 if it doesn't.
    share: f64,
    /// What is needed as long as it runs.
    pub needed: Bits,
}

/// Not a function of this program.
const NATIVE: u64 = u64::MAX;
/// For those that come back in more than `CALLS` calls.
const RARE: f64 = 1e-9;

impl Circles {
    pub fn new(blocks: &[Vec<Definition>], are_lifted: bool, are_jumps: bool) -> Circles {
        let all: Vec<&Definition> = blocks.iter().flatten().filter(|it| it.symbol.kind == FUNCTION && it.code.as_ref().is_some_and(|it| !it.0.is_empty())).collect();
        let functions: HashMap<u64, u32> = all.iter().enumerate().map(|(i, it)| (it.symbol.id, i as u32)).collect();
        let direct = |it: &Definition| -> Vec<u32> {
            it.code.as_ref().unwrap().1.iter().filter(|it| it.target.kind == FUNCTION).filter_map(|it| functions.get(&it.target.id).copied()).collect()
        };
        let mut to: Vec<Vec<u32>> = all.iter().map(|it| direct(it)).collect();
        let group = groups(&to);
        let mut places: HashMap<i32, u32> = HashMap::new();
        for (place, id) in blocks.iter().flatten().filter(|it| it.code.is_none()).flat_map(functions_in_tables) {
            let Some(function) = functions.get(&id) else { continue };
            let node = *places.entry(place).or_insert(to.len() as u32) as usize;
            if node == to.len() {
                to.push(Vec::new());
            }
            to[node].push(*function);
        }
        for (i, it) in all.iter().enumerate() {
            let (code, relocations) = it.code.as_ref().unwrap();
            let Some(function) = study(code, relocations) else { continue };
            for (number, block) in function.blocks.iter().enumerate() {
                let mut at = block.start;
                while at < block.end {
                    let end = at + length(&function.code, at as usize) as u32;
                    let it = read(&function.code, at, end);
                    if matches!(it.kind, Kind::Call | Kind::Leave) && (it.from != NONE || it.memory.is_some()) {
                        to[i].extend(place_in_table(&function, number, at).and_then(|it| places.get(&it)));
                    }
                    at = end;
                }
            }
        }
        let mut from = vec![Vec::new(); to.len()];
        for (i, to) in to.iter_mut().enumerate() {
            to.sort();
            to.dedup();
            to.iter().for_each(|it| from[*it as usize].push(i as u32));
        }
        let words = all.iter().filter_map(|it| Some((it.symbol.id, words_of(it)?))).collect();
        Circles { graph: Graph { to, from, functions: all.len() }, functions, places, group, words, are_lifted, are_jumps }
    }

    /// All calls of the function, if some of them may come back to it, or anyway.
    pub fn calls(&self, id: u64, function: &Function, anyway: bool) -> Vec<Call> {
        let Some(own) = self.functions.get(&id).copied() else { return Vec::new() };
        if !anyway && (self.graph.to[own as usize].is_empty() || self.graph.from[own as usize].is_empty()) {
            return Vec::new();
        }
        let near = self.graph.before(own, CALLS - 1);
        let mut calls = Vec::new();
        for (block, row) in function.blocks.iter().enumerate() {
            let mut at = row.start;
            while at < row.end {
                let end = at + length(&function.code, at as usize) as u32;
                let it = read(&function.code, at, end);
                if it.kind == Kind::Call {
                    let mut call = Call { at, block, callee: 0, words: None, share: 0.0, needed: Vec::new() };
                    if function.code[at as usize] == 0xE8 {
                        // Without a relocation it calls itself.
                        call.callee = match function.relocations.binary_search_by_key(&(at + 1), |it| it.offset) {
                            Ok(row) if function.relocations[row].target.kind != FUNCTION => NATIVE,
                            Ok(row) => function.relocations[row].target.id,
                            Err(_) => id,
                        };
                        call.words = self.words.get(&call.callee).copied();
                        if let Some(node) = self.functions.get(&call.callee).filter(|_| call.words.is_some()) {
                            let is_far = self.group[own as usize] == self.group[*node as usize];
                            call.share = near.get(node).copied().unwrap_or(if is_far { RARE } else { 0.0 });
                        }
                    } else if it.memory.is_none_or(|it| it.base != RSP && it.index != RSP) {
                        call.share = place_in_table(function, block, at).and_then(|it| near.get(self.places.get(&it)?)).copied().unwrap_or(0.0);
                    }
                    calls.push(call);
                }
                at = end;
            }
        }
        if anyway || calls.iter().any(|it| it.share > 0.0) { calls } else { Vec::new() }
    }
}

/// Where the block goes on after the last call before `until`, if there is one.
fn after_last_call(function: &Function, block: usize, until: u32) -> Option<u32> {
    let (mut at, mut from) = (function.blocks[block].start, None);
    while at < until {
        let end = at + length(&function.code, at as usize) as u32;
        if read(&function.code, at, end).kind == Kind::Call {
            from = Some(end);
        }
        at = end;
    }
    from
}

/// The words that it writes for a call: the first `handed` of the frame.
fn word_for_call(it: &Effect, handed: usize) -> Option<(usize, usize)> {
    [it.writes, it.touches].into_iter().find(|it| it.0 < it.1 && it.0 < handed)
}

/// Whether some way to the start of each block has written words for a call and not called anybody since.
fn are_words_there(function: &Function, all: &[Vec<Effect>], handed: usize) -> Vec<bool> {
    let mut are_there = vec![false; function.blocks.len()];
    let from: Vec<Option<u32>> = function.blocks.iter().enumerate().map(|(i, it)| after_last_call(function, i, it.end)).collect();
    let mut open: Vec<usize> = (0..function.blocks.len()).collect();
    while let Some(block) = open.pop() {
        let is_written = all[block].iter().any(|it| it.at >= from[block].unwrap_or(0) && word_for_call(it, handed).is_some());
        if is_written || from[block].is_none() && are_there[block] {
            for next in successors(function, block) {
                if !std::mem::replace(&mut are_there[next as usize], true) {
                    open.push(next as usize);
                }
            }
        }
    }
    are_there
}

/// Words that stay side by side, as an object has them.
struct Thing {
    from: usize,
    to: usize,
    is_aligned: bool,
    is_below: bool,
    /// Some call needs it.
    is_held: bool,
    /// Its new place, from where `rsp` is as the function starts.
    place: i32,
}

/// The rank of each thing, so that the likely calls keep little. Next come the things of the call that needs the fewest bytes more for the share of those that have all then.
fn ranks(things: &[Thing], calls: &[&Call]) -> Vec<usize> {
    let mut sets: BTreeMap<Bits, f64> = BTreeMap::new();
    for call in calls {
        let mut own = vec![0; things.len() / 64 + 1];
        for (i, it) in things.iter().enumerate() {
            set(&mut own, (i, i + usize::from((it.from..it.to).any(|i| has(&call.needed, i)))), true);
        }
        *sets.entry(own).or_default() += call.share;
    }
    let mut ranks = vec![usize::MAX; things.len()];
    let mut placed: Bits = vec![0; things.len() / 64 + 1];
    for rank in 0.. {
        sets.retain(|it, _| it.iter().zip(&placed).any(|it| it.0 & !it.1 != 0));
        let price = |own: &Bits| {
            let more = (0..things.len()).filter(|i| has(own, *i) && !has(&placed, *i)).map(|i| things[i].to - things[i].from).sum::<usize>();
            let share = sets.iter().filter(|it| it.0.iter().zip(own.iter().zip(&placed)).all(|it| it.0 & !it.1.0 & !it.1.1 == 0)).map(|it| *it.1).sum::<f64>();
            more as f64 / share
        };
        let Some(next) = sets.keys().map(|it| (price(it), it)).min_by(|it, other| it.0.total_cmp(&other.0)).map(|it| it.1.clone()) else { break };
        (0..things.len()).filter(|i| has(&next, *i) && !has(&placed, *i)).for_each(|i| ranks[i] = rank);
        join(&mut placed, &next);
    }
    ranks
}

/// What was won.
#[derive(Default)]
pub struct Won {
    /// By how much the frame is smaller.
    pub bytes: i32,
    pub calls: usize,
    /// By how much `rsp` goes up at them, together.
    pub lifted: i64,
}

/// Gives the function's frame another order and lets `rsp` go up at the calls that come back to it. If that wins nothing, the function is as it was.
pub fn lift(function: &mut Function, map: &Map, circles: &Circles, id: u64) -> Result<Option<Won>, Refusal> {
    if map.size <= 8 || function.calls_itself_inside() {
        return Ok(None);
    }
    let mut calls = circles.calls(id, function, false);
    if calls.is_empty() {
        return Ok(None);
    }
    let states = states(function)?;
    let units = units(function, map, &states)?;
    let (all, shared) = effects(function, map, &states)?;
    let (count, size, handed) = (map.units(), map.size, (map.room.0 + map.size) as usize / 8);
    // Where it has its whole frame.
    let mut at_bottom = HashSet::new();
    walk(function, &states, |at, _, it, before, _| {
        if it.kind == Kind::Call && before.depth == size {
            at_bottom.insert(at);
        }
        Ok(())
    })?;
    calls.retain(|it| at_bottom.contains(&it.at));
    find_needed(function, map, &mut calls, &all, &shared);
    let circles: Vec<&Call> = calls.iter().filter(|it| it.share > 0.0 && !it.needed.is_empty() && it.words.is_none_or(|it| it <= handed)).collect();
    if circles.is_empty() {
        return Ok(None);
    }
    // It may push some registers first. They stay where they are, and all else of the frame it has to take at once.
    let mut pushed = 0;
    walk(function, &states, |_, _, it, before, after| {
        if matches!(it.kind, Kind::Push | Kind::Pop) {
            pushed = pushed.max(before.depth).max(after.depth);
        }
        Ok(())
    })?;
    let mut is_whole = true;
    walk(function, &states, |_, _, _, _, after| {
        is_whole &= after.depth <= pushed || after.depth == size;
        Ok(())
    })?;
    let top = count - pushed as usize / 8;
    if !is_whole || top <= handed {
        return Ok(None);
    }

    // Whether a word and the next one stay together.
    let mut is_tied = vec![false; count];
    let mut is_below = vec![false; count];
    let mut tie = |from: usize, to: usize| (from..to.max(from + 1) - 1).for_each(|i| is_tied[i] = true);
    for it in all.iter().flatten() {
        for range in [it.reads, it.writes, it.touches] {
            tie(range.0, range.1);
            is_below[range.0..range.1].iter_mut().for_each(|to| *to |= it.is_below);
        }
        if let (Some(from), Some(to)) = (it.taken.iter().map(|it| it.0).min(), it.taken.iter().map(|it| it.1).max()) {
            tie(from, to);
        }
    }
    if handed > 0 && is_tied[handed - 1] || is_tied[top - 1] && top < count {
        return Ok(None);
    }
    let mut things: Vec<Thing> = Vec::new();
    let mut from = handed;
    for i in handed..top {
        if is_tied[i] {
            continue;
        }
        if units.is_used[from..=i].contains(&true) {
            let is_held = calls.iter().any(|it| (from..=i).any(|i| !it.needed.is_empty() && has(&it.needed, i)));
            things.push(Thing { from, to: i + 1, is_aligned: units.is_aligned[from..=i].contains(&true), is_below: is_below[from..=i].contains(&true), is_held, place: 0 });
        }
        from = i + 1;
    }
    // The first come to the top.
    let mut order: Vec<(usize, Thing)> = ranks(&things, &circles).into_iter().zip(things).collect();
    order.sort_by_key(|(rank, it)| (!it.is_below, !it.is_held, *rank, usize::MAX - it.from));
    let mut things: Vec<Thing> = order.into_iter().map(|it| it.1).collect();
    let (mut lowest, mut gaps, mut new_size) = (-pushed, Vec::new(), None);
    let with_words = |lowest: i32| 8 * handed as i32 - lowest + (8 * handed as i32 - lowest - size).rem_euclid(16);
    let mut free: i32 = things.iter().filter(|it| !it.is_held && !it.is_below).map(|it| 8 * (it.to - it.from) as i32 + 8).sum();
    for it in &mut things {
        let bytes = 8 * (it.to - it.from) as i32;
        if !it.is_held && !it.is_below {
            if free <= SAFE && new_size.is_none() {
                // It and all that follow lie below `rsp`.
                new_size = Some(with_words(lowest));
                lowest = -with_words(lowest);
            }
            free -= bytes + 8;
        }
        if let (8, false, Some(gap)) = (bytes, it.is_aligned, gaps.last()) {
            it.place = *gap;
            gaps.pop();
        } else {
            it.place = lowest - bytes;
            if it.is_aligned && (it.place - (8 * it.from as i32 - size)) % 16 != 0 {
                it.place -= 8;
                gaps.push(it.place + bytes);
            }
            lowest = it.place;
        }
        if it.is_below && it.place < -SAFE {
            return Ok(None);
        }
    }
    let new_size = new_size.unwrap_or_else(|| with_words(lowest));
    things.push(Thing { from: top, to: count, is_aligned: false, is_below: false, is_held: true, place: -pushed });
    let mut owner = vec![usize::MAX; count];
    for (i, it) in things.iter().enumerate() {
        owner[it.from..it.to].fill(i);
    }
    let thing_at = |unit: usize| owner.get(unit).and_then(|it| things.get(*it));
    let place_of = |unit: usize| if unit < handed { 8 * unit as i32 - new_size } else { thing_at(unit).map_or(-new_size, |it| it.place + 8 * (unit - it.from) as i32) };
    // By how much `rsp` goes up at a call, and where a word goes that a call hands over.
    let (mut lifts, mut higher) = (HashMap::new(), HashMap::new());
    let are_there = are_words_there(function, &all, handed);
    // Another call may have written words through such an address.
    let are_named = handed > 0 && all.iter().flatten().any(|it| it.names_words);
    for it in &circles {
        let lowest = (0..count).filter(|i| has(&it.needed, *i)).map(place_of).min().unwrap_or(0);
        // Words that it hands over go up with it: what was written since the last call, which may be more than what the function reads.
        let last = after_last_call(function, it.block, it.at);
        let own: Vec<&Effect> = all[it.block].iter().filter(|effect| last.unwrap_or(0) <= effect.at && effect.at < it.at).collect();
        let stores: Vec<&Effect> = own.iter().copied().filter(|it| word_for_call(it, handed).is_some()).collect();
        let is_there = |unit: usize| stores.iter().filter_map(|it| word_for_call(it, handed)).any(|it| (it.0..it.1).contains(&unit));
        // All have to be written in this block.
        if it.words.map_or(are_named || last.is_none() && are_there[it.block], |it| !(0..it).all(is_there)) || !stores.is_empty() && own.iter().any(|it| it.reads.0 < it.reads.1 && it.reads.0 < handed) {
            continue;
        }
        let words = stores.iter().filter_map(|it| word_for_call(it, handed)).map(|it| it.1).max().unwrap_or(0);
        let mut bytes = (new_size + lowest - 8 * words as i32) & !15;
        if let Some(first) = stores.iter().map(|it| it.at).min() {
            // From there on nothing may be in the new places of the words.
            let later = own.iter().filter(|it| it.at > first).flat_map(|it| it.taken.iter().chain([&it.reads, &it.writes, &it.touches]));
            let used: Vec<i32> = later.flat_map(|it| it.0..it.1).filter(|it| *it >= handed).map(place_of).collect();
            while bytes > 0 && used.iter().any(|it| (bytes - new_size..bytes - new_size + 8 * words as i32).contains(it)) {
                bytes -= 16;
            }
        }
        if bytes >= LEAST {
            lifts.insert(it.at, bytes);
            higher.extend(stores.iter().map(|it| (it.at, bytes)));
        }
    }
    if lifts.is_empty() && new_size == size || new_size > size {
        return Ok(None);
    }

    let moved = |place: i32, is_address: bool| -> Option<i32> {
        if is_address && map.is_outside {
            let unit = map.around(map.objects.first()?.from, 0).0;
            let it = thing_at(unit)?;
            return Some(it.place + place + size - 8 * it.from as i32);
        }
        if place >= 0 {
            return Some(place);
        }
        if place < map.room.0 {
            return Some(place + size - new_size);
        }
        let mut unit = (place + size) as usize / 8;
        if is_address {
            // It may be the end of an object.
            let object = map.objects.iter().find(|it| it.has(place))?;
            unit = map.around(object.from, object.to).0;
        }
        let it = thing_at(unit)?;
        Some(it.place + place + size - 8 * it.from as i32)
    };
    let deep = |depth: i32| if depth == size { new_size } else { depth };
    let mut changes: Vec<Change> = Vec::new();
    let mut row = 0;
    walk(function, &states, |at, end, it, before, after| {
        while row < function.relocations.len() && function.relocations[row].offset < at {
            row += 1;
        }
        let own = &function.code[at as usize..end as usize];
        if let Some(bytes) = lifts.get(&at) {
            changes.push(Change::around(at, &math(-bytes), own, &math(*bytes)));
            return Ok(());
        }
        let new = if let Some(bytes) = lowers(it) {
            let new = deep(after.depth) - deep(before.depth);
            if new == bytes {
                return Ok(());
            }
            match it.kind {
                _ if new == 0 => Vec::new(),
                Kind::Math(_) => math(new),
                _ => with_distance(&[0x48, 0x8D, 0x64, 0x24, 0], 2, RSP, -new),
            }
        } else {
            let Some(memory) = it.memory.filter(|it| it.base == RSP || it.base == RBP && before.base != Base::Other) else {
                return Ok(());
            };
            // Where nothing lies it is only the start of distances.
            let is_address = |place: i32| map.is_outside || map.objects.iter().any(|it| it.has(place));
            let base_of = |place: i32| if is_address(place) { moved(place, true).ok_or(Refusal::Base) } else { Ok(moved(place, false).unwrap_or(place + size - new_size)) };
            let (base, new_base) = match before.base {
                _ if memory.base == RSP => (-before.depth, -deep(before.depth)),
                Base::At(place) => (place, base_of(place)?),
                _ => return Err(Refusal::Base),
            };
            let place = base + memory.offset;
            let new = if it.kind == Kind::Address && it.to == RBP && memory.index == NONE { base_of(place)? } else { moved(place, it.kind == Kind::Address || memory.index != NONE).ok_or(Refusal::Used)? };
            let new = new + higher.get(&at).copied().unwrap_or(0);
            if new - new_base == memory.offset {
                return Ok(());
            }
            with_distance(own, it.form as usize, memory.base, new - new_base)
        };
        let relocation = function.relocations.get(row).filter(|it| it.offset < end).map(|it| crate::object::Relocation { offset: new.len() as u32 - (end - it.offset), ..*it });
        changes.push(Change::new(at, &new, relocation));
        Ok(())
    })?;
    function.replace(&changes);
    Ok(Some(Won { bytes: size - new_size, calls: lifts.len(), lifted: lifts.values().map(|it| *it as i64).sum() }))
}
