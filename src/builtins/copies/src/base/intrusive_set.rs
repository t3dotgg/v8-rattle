// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/intrusive-set.h

use crate::src::base::intrusive_set::IntrusiveSetIndex;
use crate::src::builtins::copies::src::compiler::turboshaft::variable_reducer::VariableReducer_9797_GetActiveLoopVariablesIndex;
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::zone::zone_containers::internal_ZoneVector_Variable_8b273;

// A set of pointer-like values (`T`) that point to memory containing the
// position inside of the set (`IntrusiveSetIndex`), to allow for O(1) insertion
// and removal without using a hash table. This set is intrusive in the sense
// that elements need to know their position inside of the set by storing an
// `IntrusiveSetIndex` somewhere. In particular, all copies of a `T` value
// should point to the same `IntrusiveSetIndex` instance. `GetIntrusiveSetIndex`
// has to be a functor that produces `IntrusiveSetIndex&` given a `T`. The
// reference has to remain valid and refer to the same memory location while the
// element is in the set and until we finish iterating over the data structure
// if the element is removed during iteration.
//
// Add(T):     amortized O(1)
// Contain(T): O(1)
// Remove(T):  O(1)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_fc91 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_9797_GetActiveLoopVariablesIndex,
}

impl IntrusiveSet_Variable_fc91 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_9797_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }

    // Adding elements while iterating is allowed.
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }

    // Removing while iterating is allowed under very specific circumstances. See
    // comment on `IntrusiveSet::iterator`.
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

// Since C++17, it is possible to have a sentinel end-iterator that is not an
// iterator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_fc91_end_iterator {
    pub _empty: u8,
}

// This iterator supports insertion (newly inserted elements will be visited
// as part of the iteration) and removal of the current element while
// iterating. Removing previously visited elements is undefined behavior.
// ATTENTION! The memory the removed element points to needs to remain alive
// until the end of the iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_fc91_iterator {
    pub set_: *const IntrusiveSet_Variable_fc91,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

impl IntrusiveSet_Variable_fc91_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_fc91) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_fc91::Index((*this).set_, result);
        result
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_fc91::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_fc91_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_fc91 {
    // These iterators are only intended for range-based for loops.
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_fc91_iterator {
        IntrusiveSet_Variable_fc91_iterator::new(this)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_fc91_end_iterator {
        IntrusiveSet_Variable_fc91_end_iterator { _empty: 0 }
    }

    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}
