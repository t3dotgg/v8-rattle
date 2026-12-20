//! A test of what the map says, and of lift.rs's rule: right before each call, garbage goes into the words of the frame that the call doesn't need.
//!
//! The machine code doesn't show which objects are in scope at a call, so the map has to be believed there (tools/frames/taken.rs). If it's wrong, another function's frame may lie over
//! something that is still used, and whether a test shows that is chance. In a program like this one it shows whenever somebody reads such a word: he gets 0xFFFFFFFFA5A5A5A5.
//! All calls get it, not only those that lift.rs changes, and the frames stay as they are.

use crate::code::{Change, Function, length};
use crate::frame::{Map, effects, states, units, walk};
use crate::lift::{Circles, find_needed, has};
use crate::polish::Kind;
use std::collections::HashSet;

const GARBAGE: [u8; 4] = [0xA5; 4];

/// Gives how many words it writes.
pub fn fill(function: &mut Function, map: &Map, circles: &Circles, id: u64) -> usize {
    if map.size <= 8 || function.calls_itself_inside() {
        return 0;
    }
    let Ok(states) = states(function) else { return 0 };
    if units(function, map, &states).is_err() {
        return 0;
    }
    let Ok((all, shared)) = effects(function, map, &states) else { return 0 };
    let mut at_bottom = HashSet::new();
    let walked = walk(function, &states, |at, _, it, before, _| {
        if it.kind == Kind::Call && before.depth == map.size {
            at_bottom.insert(at);
        }
        Ok(())
    });
    if walked.is_err() {
        return 0;
    }
    let mut calls = circles.calls(id, function, true);
    calls.retain(|it| at_bottom.contains(&it.at));
    find_needed(function, map, &mut calls, &all, &shared);
    let handed = (map.room.0 + map.size) as usize / 8;
    let (mut changes, mut count) = (Vec::new(), 0);
    for it in calls.iter().filter(|it| !it.needed.is_empty()) {
        let mut stores = Vec::new();
        for i in (handed..map.units()).filter(|i| !has(&it.needed, *i)) {
            let place = 8 * i as i32;
            match i8::try_from(place) {
                Ok(it) => stores.extend_from_slice(&[0x48, 0xC7, 0x44, 0x24, it as u8]),
                Err(_) => stores.extend_from_slice(&[&[0x48, 0xC7, 0x84, 0x24], &place.to_le_bytes()[..]].concat()),
            }
            stores.extend_from_slice(&GARBAGE);
            count += 1;
        }
        if !stores.is_empty() {
            let end = it.at + length(&function.code, it.at as usize) as u32;
            changes.push(Change::around(it.at, &stores, &function.code[it.at as usize..end as usize], &[]));
        }
    }
    if !changes.is_empty() {
        function.replace(&changes);
    }
    count
}
