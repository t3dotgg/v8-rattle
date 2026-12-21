//! A call that is the last thing a function does becomes a jump, so that its frame is gone while the other function runs. clang does that wherever it can.
//!
//! Rattle does it, too, but only in a function that has no room for objects at all, and most have some: a variable keeps its room when the optimizer moves it into registers (frame.rs), and
//! so does each argument that is a struct, as all pointers are in our text.
//! For functions that come back to themselves this way, as those of the regular expressions' tree do through `Tree::to_node`, a frame less in each turn is a third of the stack.
//!
//! After the call only the end of the function may come: it puts back the registers that it saved, and returns. The other function must find nothing in this frame: no object may be in
//! scope at the call that somebody may have a pointer to (lift.rs), and it may get no words on the stack.

use crate::code::{Change, Function, Next, length};
use crate::frame::{Map, State, effects, lowers, states, successors, units, walk};
use crate::lift::{Bits, Circles, find_needed, has, set};
use crate::object::Relocation;
use crate::polish::{Instruction, Kind, NONE, RAX, RSP, read};

/// Of a `Change`.
const LONGEST: usize = 24;
/// The registers that a function leaves as they were.
const SAVED: [u8; 6] = [3, 5, 12, 13, 14, 15];
/// `push rax`. As long as `rax` is as it was at the function's start it only makes room: nobody gives a function anything in `rax`.
const ROOM: u8 = 0x50;

/// The end of a function behind a call.
struct End {
    /// Its instructions without the return.
    code: Vec<u8>,
    /// The words that it reads from the frame.
    places: Vec<i32>,
    /// Those of them that go to a register that isn't saved: 8 bytes of nothing, or a result.
    others: Vec<i32>,
    /// The return, if it is in the call's own block.
    own: Option<u32>,
    /// The registers that are others after it.
    registers: Vec<u8>,
}

/// What comes from `at` on, in this block and those to which it goes, if that is only the function's end. `depth` is how far `rsp` is down at `at`.
fn end_of(function: &Function, start: usize, mut at: u32, mut depth: i32) -> Option<End> {
    let mut number = start;
    let mut out = End { code: Vec::new(), places: Vec::new(), others: Vec::new(), own: None, registers: Vec::new() };
    for _ in 0..4 {
        let block = &function.blocks[number];
        while at < block.end {
            let end = at + length(&function.code, at as usize) as u32;
            let it = read(&function.code, at, end);
            let own = &function.code[at as usize..end as usize];
            match it.kind {
                Kind::Return if own == [0xC3] && depth == 0 => {
                    out.own = (number == start).then_some(at);
                    return Some(out);
                }
                Kind::Nothing => {}
                Kind::Pop if it.memory.is_none() && SAVED.contains(&it.to) => {
                    out.places.push(-depth);
                    out.registers.push(it.to);
                    out.code.extend_from_slice(own);
                }
                Kind::Move if it.width == 8 && SAVED.contains(&it.to) && it.memory.is_some_and(|it| it.base == RSP && it.index == NONE && !it.is_static) => {
                    let place = it.memory.unwrap().offset - depth;
                    if place >= 0 {
                        return None;
                    }
                    out.places.push(place);
                    out.registers.push(it.to);
                    out.code.extend_from_slice(own);
                }
                // Before the jump it mustn't go to a register, in which an argument may be.
                Kind::Pop if it.memory.is_none() && it.to != RSP => {
                    out.places.push(-depth);
                    out.others.push(-depth);
                    out.code.extend_from_slice(&[0x48, 0x83, 0xC4, 0x08]);
                }
                _ if lowers(&it).is_some_and(|it| it < 0) => out.code.extend_from_slice(own),
                _ => return None,
            }
            depth += lowers(&it).unwrap_or(0);
            at = end;
        }
        number = match block.next {
            Next::Falls => number + 1,
            Next::Jump(to) => to as usize,
            _ => return None,
        };
        at = function.blocks[number].start;
    }
    None
}

fn changes_rax(it: &Instruction) -> bool {
    match it.kind {
        Kind::Nothing | Kind::Compare | Kind::Test | Kind::Look | Kind::Store | Kind::Update | Kind::Vector | Kind::Push => false,
        Kind::Other | Kind::Call => true,
        _ => it.to == RAX,
    }
}

/// Whether `rax` is at `at` still what it was at the function's start, whatever way led there. If not, `push rax` saves a value, and the `pop` behind the call is what the function gives back.
fn is_untouched(function: &Function, at: u32) -> bool {
    let mut seen = vec![false; function.blocks.len()];
    let mut open = vec![(function.blocks.partition_point(|it| it.start <= at) - 1, at)];
    while let Some((number, end)) = open.pop() {
        let mut at = function.blocks[number].start;
        while at < end {
            let next = at + length(&function.code, at as usize) as u32;
            if changes_rax(&read(&function.code, at, next)) {
                return false;
            }
            at = next;
        }
        for before in 0..function.blocks.len() {
            if !seen[before] && successors(function, before).contains(&(number as u32)) {
                seen[before] = true;
                open.push((before, function.blocks[before].end));
            }
        }
    }
    true
}

/// The call as a jump, with what names the function in it.
fn as_jump(function: &Function, at: u32, end: u32, registers: &[u8]) -> Option<(Vec<u8>, Option<Relocation>)> {
    let own = &function.code[at as usize..end as usize];
    if own[0] == 0xE8 {
        let row = function.relocations.binary_search_by_key(&(at + 1), |it| it.offset).ok()?;
        return Some((vec![0xE9, 0, 0, 0, 0], Some(Relocation { offset: 1, ..function.relocations[row] })));
    }
    let it = read(&function.code, at, end);
    let names = |register: u8| register == RSP || registers.contains(&register);
    if it.memory.is_some_and(|it| it.is_static || names(it.base) || names(it.index)) || it.memory.is_none() && (it.from == NONE || names(it.from)) {
        return None;
    }
    let mut new = own.to_vec();
    new[it.form as usize] = own[it.form as usize] & 0xC7 | 4 << 3;
    Some((new, None))
}

/// Gives how many calls are jumps now.
pub fn turn(function: &mut Function, map: &Map, circles: &Circles, id: u64) -> usize {
    if function.calls_itself_inside() {
        return 0;
    }
    let Ok(states) = states(function) else { return 0 };
    let mut ends: Vec<(u32, End)> = Vec::new();
    let found = walk(function, &states, |at, end, it, _, after: State| {
        if it.kind == Kind::Call {
            let number = function.blocks.partition_point(|it| it.start <= at) - 1;
            ends.extend(end_of(function, number, end, after.depth).map(|it| (at, it)));
        }
        Ok(())
    });
    if found.is_err() || ends.is_empty() || units(function, map, &states).is_err() {
        return 0;
    }
    let mut calls = circles.calls(id, function, true);
    calls.retain(|it| ends.iter().any(|end| end.0 == it.at) && (it.words == Some(0) || it.words.is_none() && !map.hands_over()));
    let Ok((all, shared)) = effects(function, map, &states) else { return 0 };
    find_needed(function, map, &mut calls, &all, &shared);
    let (mut changes, mut turned) = (Vec::new(), Vec::new());
    for call in calls {
        let Some((_, end)) = ends.iter().find(|end| end.0 == call.at) else { continue };
        let mut needed: Bits = call.needed.clone();
        if needed.is_empty() {
            continue;
        }
        for place in &end.places {
            set(&mut needed, map.around(*place, *place + 8), false);
        }
        let mut others: Bits = vec![0; needed.len()];
        end.others.iter().for_each(|it| set(&mut others, map.around(*it, *it + 8), true));
        let is_result = all.iter().flatten().any(|it| {
            it.taken.iter().chain(&[it.writes, it.touches]).any(|it| (it.0..it.1).any(|i| has(&others, i))) && (function.code[it.at as usize] != ROOM || !is_untouched(function, it.at))
        });
        if is_result || (0..map.units()).any(|i| has(&needed, i)) {
            continue;
        }
        let after = call.at + length(&function.code, call.at as usize) as u32;
        let Some((jump, relocation)) = as_jump(function, call.at, after, &end.registers) else { continue };
        if let Some(own) = end.own {
            // The rest stays where it is.
            changes.push(Change::none(call.at));
            let mut at = after;
            while at < own {
                let next = at + length(&function.code, at as usize) as u32;
                let it = read(&function.code, at, next);
                if it.kind == Kind::Pop && !SAVED.contains(&it.to) {
                    changes.push(Change::new(at, &[0x48, 0x83, 0xC4, 0x08], None));
                }
                at = next;
            }
            changes.push(Change::new(own, &jump, relocation));
        } else if end.code.len() + jump.len() <= LONGEST {
            let relocation = relocation.map(|it| Relocation { offset: it.offset + end.code.len() as u32, ..it });
            changes.push(Change::new(call.at, &[&end.code[..], &jump].concat(), relocation));
            let mut at = after;
            while at < function.blocks[call.block].end {
                changes.push(Change::none(at));
                at += length(&function.code, at as usize) as u32;
            }
        } else {
            continue;
        }
        turned.push(call.block);
    }
    if !turned.is_empty() {
        function.replace(&changes);
        for number in &turned {
            function.blocks[*number].next = Next::Stops;
        }
    }
    turned.len()
}
