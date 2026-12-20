// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/transitions-inl.h, src/objects/transitions.cc, src/objects/transitions.h
// What libv8.so has in another form than src/objects/transitions.rs, or alone.

use super::*;
use crate::src::base::logging::check_eq;

impl TransitionsAccessor {
    pub unsafe fn insert_helper(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        name: DirectHandle<Name>,
        target: DirectHandle<Map>,
        flag: TransitionKindFlag,
    ) {
        let encoding = Self::get_encoding_map(isolate, map);
        Map::set_back_pointer(target.deref().arrow(), map.deref().base, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // If the map doesn't have any transitions at all yet, install the new one.
        if matches!(encoding, TransitionsAccessorEncoding::Uninitialized | TransitionsAccessorEncoding::MigrationTarget)
        {
            if matches!(flag, TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION) {
                Self::replace_transitions(
                    isolate,
                    map,
                    TaggedUnionMapTransitionArray::from_tagged_weak::<Map>(make_weak::<Map>(target.deref())),
                );
                return;
            }
            // If the flag requires a full TransitionArray, allocate one.
            let result = Factory::new_transition_array(Isolate::factory(isolate), 1, 0);
            TransitionArray::set(result.arrow().arrow().arrow(), 0, name.deref(), TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(target.deref())));
            Self::replace_transitions_direct_handle(isolate, map, result);
            return;
        }
        if matches!(encoding, TransitionsAccessorEncoding::WeakRef) {
            let mut simple_transition = Self::get_simple_transition(isolate, map);
            if matches!(flag, TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION) {
                let key = Self::get_simple_transition_key(simple_transition);
                let old_details = Map::get_last_descriptor_details(simple_transition.arrow());
                let new_details = Self::get_target_details(name.deref(), target.deref());
                if Name::equals(key.arrow(), name.deref())
                    && old_details.kind() == new_details.kind()
                    && old_details.attributes() == new_details.attributes()
                {
                    Self::replace_transitions(
                        isolate,
                        map,
                        TaggedUnionMapTransitionArray::from_tagged_weak::<Map>(make_weak::<Map>(target.deref())),
                    );
                    return;
                }
            }
            // Otherwise allocate a full TransitionArray with slack for a new entry.
            let result = Factory::new_transition_array(Isolate::factory(isolate), 1, 1);
            // Reload `simple_transition`. Allocations might have caused it to be
            // cleared.
            simple_transition = Self::get_simple_transition(isolate, map);
            if simple_transition.base.is_null() {
                TransitionArray::set(result.arrow().arrow().arrow(), 0, name.deref(), TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(target.deref())));
                Self::replace_transitions_direct_handle(isolate, map, result);
                return;
            }
            // Insert the original transition in index 0.
            TransitionArray::set(result.arrow().arrow().arrow(), 0, Self::get_simple_transition_key(simple_transition), TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(simple_transition)));
            // Search for the correct index to insert the new transition.
            let mut insertion_index: i32 = 0;
            let index: i32 = if matches!(flag, TransitionKindFlag::SPECIAL_TRANSITION) {
                TransitionArray::search_special(
                    result.arrow().arrow().arrow(),
                    cast::<Tagged<Name>, Tagged<Symbol>, Symbol, Name>(name.deref()),
                    false,
                    &raw mut insertion_index,
                )
            } else {
                let details = Self::get_target_details(name.deref(), target.deref());
                TransitionArray::search(
                    result.arrow().arrow().arrow(),
                    details.kind(),
                    name.deref(),
                    details.attributes(),
                    &raw mut insertion_index,
                )
            };
            TransitionArray::set_number_of_transitions(result.arrow().arrow().arrow(), 2);
            if insertion_index == 0 {
                // If the new transition will be inserted in index 0, move the original
                // transition to index 1.
                TransitionArray::set(result.arrow().arrow().arrow(), 1, Self::get_simple_transition_key(simple_transition), TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(simple_transition)));
            }
            TransitionArray::set_key(result.arrow().arrow().arrow(), insertion_index, name.deref());
            TransitionArray::set_raw_target(result.arrow().arrow().arrow(), insertion_index, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(target.deref())));
            Self::replace_transitions_direct_handle(isolate, map, result);
            return;
        }
        // At this point, we know that the map has a full TransitionArray.
        let mut insertion_index = NOT_FOUND;
        let is_special_transition = matches!(flag, TransitionKindFlag::SPECIAL_TRANSITION);
        let details: PropertyDetails = if is_special_transition {
            PropertyDetails::empty(PropertyCellType::NO_CELL)
        } else {
            Self::get_target_details(name.deref(), target.deref())
        };
        let array = Self::get_transition_array_map(isolate, map);
        let mut number_of_transitions = TransitionArray::number_of_transitions(array.arrow());
        let index: i32 = if is_special_transition {
            TransitionArray::search_special(
                array.arrow(),
                cast::<Tagged<Name>, Tagged<Symbol>, Symbol, Name>(name.deref()),
                false,
                &raw mut insertion_index,
            )
        } else {
            TransitionArray::search(
                array.arrow(),
                details.kind(),
                name.deref(),
                details.attributes(),
                &raw mut insertion_index,
            )
        };
        // If an existing entry was found, overwrite it and return.
        if index != NOT_FOUND {
            let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::full_transition_array_access(isolate)));
            TransitionArray::set_raw_target(array.arrow(), index, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(target.deref())));
            return;
        }
        let mut new_nof = number_of_transitions.wrapping_add(1);
        let _cmp = cmp_le_impl_i32(new_nof, Self::MAX_NUMBER_OF_TRANSITIONS);
        rt::check!(_cmp, v8_fatal, c"new_nof <= kMaxNumberOfTransitions");
        // If there is enough capacity, insert new entry into the existing array.
        if new_nof <= TransitionArray::capacity(array.arrow()) {
            let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::full_transition_array_access(isolate)));
            TransitionArray::set_number_of_transitions(array.arrow(), new_nof);
            let mut i = number_of_transitions;
            while i > insertion_index {
                TransitionArray::set_key(array.arrow(), i, TransitionArray::get_key(array.arrow(), i - 1));
                TransitionArray::set_raw_target(
                    array.arrow(),
                    i,
                    TransitionArray::get_raw_target(array.arrow(), i - 1),
                );
                i -= 1;
            }
            TransitionArray::set_key(array.arrow(), insertion_index, name.deref());
            TransitionArray::set_raw_target(array.arrow(), insertion_index, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<Map>(make_weak::<Map>(target.deref())));
            // The new size exceeds the threshold for linear search, sort the array
            // for binary search later.
            if new_nof == TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH + 1 {
                TransitionArray::sort(array.arrow(), false);
            }
            return;
        }
        // We're gonna need a bigger TransitionArray.
        let slack = Map::slack_for_array_size(number_of_transitions, Self::MAX_NUMBER_OF_TRANSITIONS);
        // TODO(375937549): Convert these to uint32_t.
        let result = Factory::new_transition_array(Isolate::factory(isolate), new_nof as u32, slack as u32);
        // The map's transition array may have shrunk during the allocation above as
        // it was weakly traversed, though it is guaranteed not to disappear. Trim the
        // result copy if needed, and recompute variables.
        let array = Self::get_transition_array_map(isolate, map);
        if TransitionArray::number_of_transitions(array.arrow()) != number_of_transitions {
            let index: i32 = if is_special_transition {
                TransitionArray::search_special(
                    array.arrow(),
                    cast::<Tagged<Name>, Tagged<Symbol>, Symbol, Name>(name.deref()),
                    false,
                    &raw mut insertion_index,
                )
            } else {
                TransitionArray::search(
                    array.arrow(),
                    details.kind(),
                    name.deref(),
                    details.attributes(),
                    &raw mut insertion_index,
                )
            };
            check_eq!(index, NOT_FOUND, c"index == kNotFound");
            number_of_transitions = TransitionArray::number_of_transitions(array.arrow());
            new_nof = number_of_transitions.wrapping_add(1);
            TransitionArray::set_number_of_transitions(result.arrow().arrow().arrow(), new_nof);
        }
        if TransitionArray::has_prototype_transitions(array.arrow()) {
            TransitionArray::set_prototype_transitions(
                result.arrow().arrow().arrow(),
                TransitionArray::get_prototype_transitions(array.arrow()),
            );
        }
        if TransitionArray::has_side_step_transitions(array.arrow()) {
            TransitionArray::set_side_step_transitions(
                result.arrow().arrow().arrow(),
                TransitionArray::get_side_step_transitions(array.arrow()),
            );
        }
        let mut i: i32 = 0;
        while i < insertion_index {
            TransitionArray::set(
                result.arrow().arrow().arrow(),
                i,
                TransitionArray::get_key(array.arrow(), i),
                TransitionArray::get_raw_target(array.arrow(), i),
            );
            i += 1;
        }
        TransitionArray::set(
            result.arrow().arrow().arrow(),
            insertion_index,
            name.deref(),
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                Map,
            >(make_weak::<Map>(target.deref())),
        );
        for i in insertion_index..number_of_transitions {
            TransitionArray::set(
                result.arrow().arrow().arrow(),
                i + 1,
                TransitionArray::get_key(array.arrow(), i),
                TransitionArray::get_raw_target(array.arrow(), i),
            );
        }
        // The new size exceeds the threshold for linear search, sort the array
        // for binary search later.
        if new_nof == TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH + 1 {
            TransitionArray::sort(result.arrow().arrow().arrow(), false);
        }
        Self::replace_transitions_direct_handle(isolate, map, result);
    }
}
