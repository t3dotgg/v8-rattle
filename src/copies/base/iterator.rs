// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::iterator::{begin_ref, end_ref, reverse_iterator};
use crate::lib::set::SetBlock;
use crate::lib::tree::{TreeConstIteratorBlock, __tree_node, ne_tree_const_iterator};
use crate::lib::tuple::{TupleOptionalObjectRef, apply, get_t_0_tuple_2, get_t_1_tuple_2, tuple_2};
use crate::lib::utility::IntegerSequence0;
use crate::src::base::iterator::{
    IteratorRangeBlockPtrTreeConstIteratorTupleIterator, TupleIterator, TupleIteratorDerefClosure,
    TupleIteratorDerefClosureMapRef, TupleIteratorIncClosure, TupleIteratorIncClosureMapRef, TupleIteratorMapRef,
    iterator_range, make_iterator_range,
};
use crate::src::codegen::reglist_base::{RegListBase, RegListBaseReverseIterator};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::heap_refs::{MapRef, ObjectRef, OptionalRef};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::copies::lib::iterator::{
    rbegin_liftoff_var_state, rbegin_register_reg_list_base, rend_liftoff_var_state, rend_register_reg_list_base,
};
use crate::src::copies::lib::tuple::apply_deref_closure;
use crate::src::interpreter::bytecode_generator::DeferredCommandsEntry;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneSetBlock, ZoneVector};

/// {Reversed} returns a container adapter usable in a range-based "for"
/// statement for iterating a reversible container in reverse order.
///
/// Example:
///
///   std::vector<int> v = ...;
///   for (int i : base::reversed(v)) {
///     // iterates through v from back to front
///   }
///
/// The signature avoids binding to temporaries (T&& / const T&) on purpose. The
/// lifetime of a temporary would not extend to a range-based for loop using it.
pub unsafe fn reversed_register(t: RegListBase<Register>) -> iterator_range<RegListBaseReverseIterator<Register>> {
    make_iterator_range::<RegListBaseReverseIterator<Register>>(
        rbegin_register_reg_list_base(t),
        rend_register_reg_list_base(t),
    )
}

pub unsafe fn reversed_liftoff_var_state(
    t: *mut SmallZoneVector<LiftoffVarState, 16>,
) -> iterator_range<reverse_iterator<*mut LiftoffVarState>> {
    make_iterator_range::<reverse_iterator<*mut LiftoffVarState>>(
        rbegin_liftoff_var_state(t),
        rend_liftoff_var_state(t),
    )
}

/// {iterate_without_first} returns a container adapter usable in a range-based
/// "for" statement for iterating all elements without the first in a forward
/// order. It performs a check whether the container is empty.
pub unsafe fn iterate_without_first(
    t: *mut ZoneVector<DeferredCommandsEntry>,
) -> iterator_range<*mut DeferredCommandsEntry> {
    let mut new_begin = begin_ref::<ZoneVector<DeferredCommandsEntry>, *mut DeferredCommandsEntry>(t);
    new_begin = new_begin.add(1);
    make_iterator_range::<*mut DeferredCommandsEntry>(
        new_begin,
        end_ref::<ZoneVector<DeferredCommandsEntry>, *mut DeferredCommandsEntry>(t),
    )
}

impl TupleIteratorIncClosureMapRef {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        iterators: *mut *const MapRef,
        iterators_2: *mut *const OptionalRef<ObjectRef>,
    ) {
        *iterators = (*iterators).add(1);
        *iterators_2 = (*iterators_2).add(1);
    }
}

impl TupleIteratorIncClosure<TreeConstIteratorBlock, *mut *mut Block> {
    #[inline]
    pub unsafe fn call(this: *const Self, iterators: *mut TreeConstIteratorBlock, iterators_2: *mut *mut *mut Block) {
        TreeConstIteratorBlock::inc(iterators);
        *iterators_2 = (*iterators_2).add(1);
    }
}

impl TupleIteratorMapRef {
    #[inline]
    pub unsafe fn deref(this: *const Self) -> TupleOptionalObjectRef {
        apply::<
            *mut TupleIteratorDerefClosureMapRef,
            *const TupleOptionalObjectRef,
            TupleOptionalObjectRef,
            TupleIteratorDerefClosureMapRef,
            *const TupleOptionalObjectRef,
            *const MapRef,
            *const OptionalRef<ObjectRef>,
            0,
            0,
            0,
            0,
            0,
            0,
        >(
            &mut TupleIteratorDerefClosureMapRef { _empty: 0, _of: std::marker::PhantomData }, &raw const (*this).its
        )
    }

    #[inline]
    pub unsafe fn not_equal_impl(this: *const Self, other: *const Self, p2: IntegerSequence0<usize>) -> bool {
        *get_t_0_tuple_2::<*const MapRef, *const OptionalRef<ObjectRef>>(&raw const (*this).its)
            != *get_t_0_tuple_2::<*const MapRef, *const OptionalRef<ObjectRef>>(&raw const (*other).its)
            || *get_t_1_tuple_2::<*const MapRef, *const OptionalRef<ObjectRef>>(&raw const (*this).its)
                != *get_t_1_tuple_2::<*const MapRef, *const OptionalRef<ObjectRef>>(&raw const (*other).its)
    }
}

impl TupleIterator<TreeConstIteratorBlock, *mut *mut Block> {
    #[inline]
    pub unsafe fn deref(this: *const Self) -> tuple_2<*const *const Block, *mut *mut Block> {
        apply_deref_closure(
            &mut TupleIteratorDerefClosure::<TreeConstIteratorBlock, *mut *mut Block> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            &raw const (*this).its,
        )
    }

    #[inline]
    pub unsafe fn not_equal_impl(this: *const Self, other: *const Self, p2: IntegerSequence0<usize>) -> bool {
        ne_tree_const_iterator::<*const Block, __tree_node<*const Block, *const Block>>(
            *get_t_0_tuple_2::<TreeConstIteratorBlock, *mut *mut Block>(&raw const (*this).its),
            *get_t_0_tuple_2::<TreeConstIteratorBlock, *mut *mut Block>(&raw const (*other).its),
        ) || *get_t_1_tuple_2::<TreeConstIteratorBlock, *mut *mut Block>(&raw const (*this).its)
            != *get_t_1_tuple_2::<TreeConstIteratorBlock, *mut *mut Block>(&raw const (*other).its)
    }
}

impl TupleIteratorDerefClosureMapRef {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        this_iterators: *const MapRef,
        this_iterators_2: *const OptionalRef<ObjectRef>,
    ) -> TupleOptionalObjectRef {
        TupleOptionalObjectRef::with_t(this_iterators, this_iterators_2)
    }
}

impl TupleIteratorDerefClosure<TreeConstIteratorBlock, *mut *mut Block> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        this_iterators: *const TreeConstIteratorBlock,
        this_iterators_2: *mut *mut Block,
    ) -> tuple_2<*const *const Block, *mut *mut Block> {
        tuple_2::<*const *const Block, *mut *mut Block>::with_t(
            TreeConstIteratorBlock::deref::<*const Block>(this_iterators),
            this_iterators_2,
        )
    }
}

/// `zip` creates an iterator_range from multiple containers. It can be used to
/// iterate over multiple containers at once. For instance:
///
///    std::vector<int> arr = { 2, 4, 6 };
///    std::set<double> set = { 3.5, 4.5, 5.5 };
///    for (auto [i, d] : base::zip(arr, set)) {
///      std::cout << i << " and " << d << std::endl;
///    }
///
/// Prints "2 and 3.5", "4 and 4.5" and "6 and 5.5".
pub unsafe fn zip_map_ref(
    containers: *const ZoneVector<MapRef>,
    containers_2: *const ZoneVector<OptionalRef<ObjectRef>>,
) -> iterator_range<TupleIteratorMapRef> {
    make_iterator_range::<TupleIteratorMapRef>(
        TupleIteratorMapRef::new(
            ZoneVector::<MapRef>::begin_const(containers),
            ZoneVector::<OptionalRef<ObjectRef>>::begin_const(containers_2),
        ),
        TupleIteratorMapRef::new(
            ZoneVector::<MapRef>::end_const(containers),
            ZoneVector::<OptionalRef<ObjectRef>>::end_const(containers_2),
        ),
    )
}

pub unsafe fn zip_block(
    containers: *mut ZoneSetBlock,
    containers_2: *mut ZoneVector<*mut Block>,
) -> IteratorRangeBlockPtrTreeConstIteratorTupleIterator {
    make_iterator_range::<TupleIterator<TreeConstIteratorBlock, *mut *mut Block>>(
        TupleIterator::<TreeConstIteratorBlock, *mut *mut Block>::new(
            SetBlock::begin(containers as *mut SetBlock),
            ZoneVector::<*mut Block>::begin(containers_2),
        ),
        TupleIterator::<TreeConstIteratorBlock, *mut *mut Block>::new(
            SetBlock::end(containers as *mut SetBlock),
            ZoneVector::<*mut Block>::end(containers_2),
        ),
    )
}
