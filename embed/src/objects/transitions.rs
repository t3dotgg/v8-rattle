// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/transitions-inl.h, src/objects/transitions.cc, src/objects/transitions.h
// What libv8.so has in another form than src/objects/transitions.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;

impl TransitionsAccessor {
    /// Traverse the transition tree in preorder.
    #[inline]
    pub unsafe fn traverse_transition_tree(
        this: *mut Self,
        callback: *const function<__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)>>,
    ) {
        // Make sure that we do not allocate in the callback.
        let mut no_gc = DisallowGarbageCollection::new();
        rt::object!(
            mutex_guard = MutexGuardIf::construct(
                Isolate::full_transition_array_access((*this).isolate),
                (*this).concurrent_access
            )
        );
        Self::traverse_transition_tree_internal(this, callback, &raw mut no_gc);
    }
}

impl TransitionsAccessor {
    /// Find all transitions with given name and calls the callback.
    /// Neither GCs nor operations requiring Isolate::full_transition_array_access
    /// lock are allowed inside the callback.
    /// If any of the GC- or lock-requiring processing is necessary, it has to be
    /// done outside of the callback.
    pub unsafe fn for_each_transition_to(
        this: *mut Self,
        name: Tagged<Name>,
        callback: *const function<__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)>>,
        no_gc: *mut DisallowGarbageCollection,
    ) {
        match Self::encoding(this) {
            TransitionsAccessorEncoding::PrototypeInfo
            | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
            | TransitionsAccessorEncoding::Uninitialized
            | TransitionsAccessorEncoding::MigrationTarget => {}
            TransitionsAccessorEncoding::WeakRef => {
                let target = cast::<Map, HeapObject, _, Tagged<Map>>(
                    (*this).raw_transitions.base.get_heap_object_assume_weak_weak(),
                );
                let descriptor = Map::last_added(target.arrow());
                let descriptors = Map::instance_descriptors_with_acquire_load_tag(target.arrow(), ACQUIRE_LOAD);
                let key = DescriptorArray::get_key(descriptors.arrow(), descriptor);
                if key.base.base.eq(name.base.base) {
                    function::call_3(callback, target);
                }
            }
            TransitionsAccessorEncoding::FullTransitionArray => {
                rt::object!(
                    guard = MutexGuardIf::construct(
                        Isolate::full_transition_array_access((*this).isolate),
                        (*this).concurrent_access
                    )
                );
                TransitionArray::for_each_transition_to(Self::transitions(this).arrow(), name, callback);
            }
        }
    }
}

impl TransitionsAccessor {
    pub unsafe fn traverse_transition_tree_internal(
        this: *mut Self,
        callback: *const function<__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)>>,
        no_gc: *mut DisallowGarbageCollection,
    ) {
        // Mostly arbitrary but more than enough to run the test suite in static
        // memory.
        rt::object!(
            SmallVector<Tagged<Map>, 16>,
            stack = <SmallVector<Tagged<Map>, 16>>::construct::<{ INLINE_SIZE_16 }>()
        );
        SmallVector::emplace_back(stack, &raw mut (*this).map);
        // Pre-order iterative depth-first-search.
        while !SmallVector::empty(stack) {
            let current_map = *SmallVector::back_mut(stack);
            SmallVector::pop_back(stack, 1);
            function::call_3(callback, current_map);
            let raw_transitions = TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_3::<UnionTransitionArray>(Map::raw_transitions_with_acquire_load_tag(current_map.arrow(), ACQUIRE_LOAD));
            let encoding = Self::get_encoding((*this).isolate, raw_transitions);
            match encoding {
                TransitionsAccessorEncoding::PrototypeInfo
                | TransitionsAccessorEncoding::PrototypeSharedClosureInfo
                | TransitionsAccessorEncoding::Uninitialized
                | TransitionsAccessorEncoding::MigrationTarget => {}
                TransitionsAccessorEncoding::WeakRef => {
                    SmallVector::emplace_back(
                        stack,
                        &mut cast::<Map, HeapObject, _, Tagged<Map>>(
                            raw_transitions.base.get_heap_object_assume_weak_weak(),
                        ),
                    );
                }
                TransitionsAccessorEncoding::FullTransitionArray => {
                    let transitions = cast::<TransitionArray, HeapObject, _, Tagged<TransitionArray>>(
                        raw_transitions.base.get_heap_object_assume_strong(),
                    );
                    if TransitionArray::has_prototype_transitions(transitions.arrow()) {
                        let proto_trans = TransitionArray::get_prototype_transitions(transitions.arrow());
                        let length = TransitionArray::number_of_prototype_transitions(proto_trans);
                        for i in 0..length {
                            let index = TransitionArray::PROTO_TRANSITION_HEADER_SIZE + i;
                            let target = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                                proto_trans.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                                index,
                            );
                            let mut heap_object = TaggedHeapObject::new();
                            if target.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                                SmallVector::emplace_back(
                                    stack,
                                    &mut cast::<Map, HeapObject, _, Tagged<Map>>(heap_object),
                                );
                            }
                        }
                    }
                    let mut i: i32 = 0;
                    while i < TransitionArray::number_of_transitions(transitions.arrow()) {
                        SmallVector::emplace_back(stack, &mut TransitionArray::get_target(transitions.arrow(), i));
                        i += 1;
                    }
                }
            }
        }
    }
}

impl TransitionArray {
    /// Find all transitions with given name and calls the callback.
    pub unsafe fn for_each_transition_to(
        this: *mut Self,
        name: Tagged<Name>,
        callback: *const function<__policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)>>,
    ) {
        let mut transition = Self::search_name(this, name, false, ptr::null_mut());
        if transition == Self::NOT_FOUND {
            return;
        }
        let nof_transitions = Self::number_of_transitions(this);
        let key = Self::get_key(this, transition);
        while transition < nof_transitions && Self::get_key(this, transition).base.base.eq(key.base.base) {
            let target = Self::get_target(this, transition);
            function::call_3(callback, target);
            transition += 1;
        }
    }
}
