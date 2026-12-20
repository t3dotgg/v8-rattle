//! Functions whose machine code is the same become one, as with `--icf=all` in lld, by which our opponent is linked. Copies of
//! a template for other types often are. Pointers to them become the same, too.

use crate::object::{DESCRIPTOR, Definition, FUNCTION, Object, STATIC, Symbol, THUNK, block_of, definitions, targets, word64};
use std::collections::{HashMap, HashSet};

/// Each bit of both changes all bits of the result, as in wyhash.
fn mix(state: u64, word: u64) -> u64 {
    let product = (state ^ 0xA076_1D64_78BD_642F) as u128 * (word ^ 0xE703_7ED1_A0B4_28DB) as u128;
    product as u64 ^ (product >> 64) as u64
}

fn hash(bytes: &[u8]) -> u64 {
    bytes.chunks(8).fold(bytes.len() as u64, |state, it| {
        let mut word = [0; 8];
        word[..it.len()].copy_from_slice(it);
        mix(state, u64::from_le_bytes(word))
    })
}

fn has_code(it: &Definition) -> bool {
    it.code.as_ref().is_some_and(|code| !code.0.is_empty())
}

/// The function that stands for each of those that are the same as another. `rank` says which of them that is: the lowest.
/// A thunk without code of its own has the address of the function after it, so it follows it.
pub fn same(blocks: &[Vec<Definition>], rank: impl Fn(Symbol) -> usize) -> HashMap<Symbol, Symbol> {
    // The linker writes an adapter for each function that C calls. It finds them by constants that begin with the function's id
    // (abi/ffi/foreign/src/crossing.rt), so such a function keeps its id.
    let is_data = |it: &&Definition| it.symbol.kind == STATIC && it.data.len() >= 8;
    let called: HashSet<u64> = blocks.iter().flatten().filter(is_data).map(|it| word64(it.data, 0)).collect();
    let mut functions: Vec<&Definition> = Vec::new();
    let mut numbers: HashMap<Symbol, usize> = HashMap::new();
    for all in blocks {
        for (i, it) in all.iter().enumerate() {
            if !matches!(it.symbol.kind, FUNCTION | THUNK) || it.code.is_none() {
                continue;
            }
            if has_code(it) {
                numbers.insert(it.symbol, functions.len());
                functions.push(it);
            } else if all.get(i + 1).is_some_and(|next| has_code(next)) {
                numbers.insert(it.symbol, functions.len());
            }
        }
    }
    // All start as the same as those that have the same bytes, and differ as soon as something differs to which they refer.
    let outside = |it: &Symbol| mix(it.id, (it.kind as u64) << 8 | it.more as u64);
    let own: Vec<u64> = functions.iter().map(|it| {
        let (code, relocations) = it.code.as_ref().unwrap();
        relocations.iter().fold(hash(code), |state, it| {
            let target = if numbers.contains_key(&it.target) { 0 } else { outside(&it.target) };
            mix(mix(state, (it.offset as u64) << 40 | (it.field as u64) << 32 | it.more as u64), target)
        })
    }).collect();
    let inside: Vec<Vec<usize>> = functions.iter().map(|it| {
        it.code.as_ref().unwrap().1.iter().filter_map(|it| numbers.get(&it.target).copied()).collect()
    }).collect();
    let count = |classes: &[u64]| {
        let mut all = classes.to_vec();
        all.sort_unstable();
        all.dedup();
        all.len()
    };
    let (mut classes, mut before) = (own.clone(), 0);
    loop {
        let now = count(&classes);
        if now == before {
            break;
        }
        before = now;
        classes = (0..functions.len()).map(|i| inside[i].iter().fold(own[i], |state, it| mix(state, classes[*it]))).collect();
    }

    let mut first: HashMap<u64, usize> = HashMap::new();
    for i in 0..functions.len() {
        let best = first.entry(classes[i]).or_insert(i);
        let key = |i: usize| (!called.contains(&functions[i].symbol.id), rank(functions[i].symbol));
        if key(i) < key(*best) {
            *best = i;
        }
    }
    // A hash alone proves nothing. Each function has to have the bytes of the one that stands for it, and to refer to the same, or to what the same function stands for.
    let stands = |it: usize| first[&classes[it]];
    let is_same_target = |one: &Symbol, two: &Symbol| match (numbers.get(one), numbers.get(two)) {
        (Some(one), Some(two)) => stands(*one) == stands(*two),
        _ => one == two,
    };
    for i in 0..functions.len() {
        let (one, two) = (functions[i].code.as_ref().unwrap(), functions[stands(i)].code.as_ref().unwrap());
        let is_same = one.0 == two.0 && one.1.len() == two.1.len() && one.1.iter().zip(&two.1).all(|(one, two)| {
            one.offset == two.offset && one.field == two.field && one.more == two.more && is_same_target(&one.target, &two.target)
        });
        assert!(is_same, "two functions have the same hash");
    }
    let mut found = HashMap::new();
    for (&symbol, &number) in &numbers {
        let other = functions[stands(number)].symbol;
        if other != functions[number].symbol && !called.contains(&functions[number].symbol.id) {
            found.insert(symbol, other);
        }
    }
    // Each function has a descriptor of its own, so there were three for one address. That of a function that C calls stays, and stands for no other, since the linker asks by its id
    // what C gets.
    let mut described: HashMap<usize, &Definition> = HashMap::new();
    for it in blocks.iter().flatten().filter(|it| it.symbol.kind == DESCRIPTOR) {
        let Some(number) = numbers.get(&Symbol { kind: THUNK, ..it.symbol }).map(|it| stands(*it)) else {
            continue;
        };
        if called.contains(&it.symbol.id) {
            continue;
        }
        match described.get(&number) {
            None => {
                described.insert(number, it);
            }
            Some(first) => {
                assert!(contents(it) == contents(first), "a descriptor has something beside the address of its function");
                found.insert(it.symbol, first.symbol);
            }
        }
    }
    found
}

/// All of a descriptor but its name and whose it is.
fn contents(it: &Definition) -> Vec<u8> {
    let own = [&[THUNK][..], &it.symbol.id.to_le_bytes()].concat();
    let start = it.interface.as_ptr() as usize + it.interface.len() - it.whole.as_ptr() as usize;
    let at = it.whole[start..].windows(own.len()).position(|it| it == own).expect("a descriptor has the address of its function");
    [&it.whole[start..start + at], &it.whole[start + at + own.len()..]].concat()
}

/// The blocks without those functions, and with all that refers to them led to the ones that stay.
pub fn fold(object: &Object, blocks: &[Vec<Definition>], same: &HashMap<Symbol, Symbol>) -> Vec<Vec<u8>> {
    let mut out = Vec::with_capacity(blocks.len());
    for (block, all) in object.blocks.iter().zip(blocks) {
        let mut new = block.to_vec();
        for (at, target) in targets(block) {
            if let Some(other) = same.get(&target) {
                new[at] = other.kind;
                new[at + 1..at + 9].copy_from_slice(&other.id.to_le_bytes());
            }
        }
        // The same places in the copy.
        let start = block.as_ptr() as usize;
        let rest: Vec<&[u8]> = all.iter().filter(|it| !same.contains_key(&it.symbol)).map(|it| {
            let at = it.whole.as_ptr() as usize - start;
            &new[at..at + it.whole.len()]
        }).collect();
        if !rest.is_empty() {
            out.push(block_of(&rest));
        }
    }
    out
}

/// How many bytes of code these are.
pub fn size(blocks: &[Vec<Definition>], same: &HashMap<Symbol, Symbol>) -> usize {
    let all = blocks.iter().flatten().filter(|it| same.contains_key(&it.symbol));
    all.map(|it| it.code.as_ref().map_or(0, |code| code.0.len().next_multiple_of(16))).sum()
}

pub fn read_all<'a>(object: &'a Object) -> Vec<Vec<Definition<'a>>> {
    object.blocks.iter().map(|it| definitions(it)).collect()
}
