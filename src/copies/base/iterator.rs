// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use std::marker::PhantomData;
use crate::lib::iterator::{begin_mut_iterator_range, end_mut_iterator_range, end_mut_zone_vector, reverse_iterator};
use crate::lib::set::SetBlock;
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::tuple::{get_copy_ptr_0, get_copy_ptr_1, tuple_2};
use crate::lib::utility::integer_sequence_2;
use crate::src::base::iterator::{
    DerefClosure, DerefClosureBlock, IncClosure, IncClosureBlock, TupleIteratorBlock, TupleIteratorMapRef,
    iterator_range, make_iterator_range,
};
use crate::src::base::small_vector::SmallVector;
use crate::src::codegen::reglist_base::{RegListBase, RegListBaseReverseIterator};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::backend::instruction::InstructionBlock;
use crate::src::compiler::heap_refs::{MapRef, OptionalObjectRef};
use crate::src::compiler::turboshaft::graph::{Block, OpIndexIterator, OperationIterator};
use crate::src::copies::lib::iterator::{
    begin_mut_deferred_commands_entry, rbegin_exception_handler_trampoline_builder_move, rbegin_instruction_blocks,
    rbegin_mut_register_reg_list_base, rend_exception_handler_trampoline_builder_move, rend_instruction_blocks,
    rend_mut_register_reg_list_base,
};
use crate::src::copies::lib::tuple::{
    apply_block, apply_map_ref, get_copy_block_tree_const_iterator_0, get_copy_block_tree_const_iterator_1,
};
use crate::src::interpreter::bytecode_generator::DeferredCommandsEntry;
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilderMove;
use crate::src::zone::zone_containers::{InstructionBlocks, ZoneSetBlock, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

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
pub unsafe fn reversed_exception_handler_trampoline_builder_move(
    t: Ptr<SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>,
) -> iterator_range<reverse_iterator<Ptr<ExceptionHandlerTrampolineBuilderMove>>> {
    make_iterator_range(
        rbegin_exception_handler_trampoline_builder_move(t),
        rend_exception_handler_trampoline_builder_move(t),
    )
}

pub unsafe fn reversed_instruction_blocks(
    t: Ptr<InstructionBlocks>,
) -> iterator_range<reverse_iterator<Ptr<Ptr<InstructionBlock>>>> {
    make_iterator_range(rbegin_instruction_blocks(t), rend_instruction_blocks(t))
}

pub unsafe fn reversed_register(t: RegListBase<Register>) -> iterator_range<RegListBaseReverseIterator<Register>> {
    make_iterator_range(rbegin_mut_register_reg_list_base(t), rend_mut_register_reg_list_base(t))
}

/// {IterateWithoutLast} returns a container adapter usable in a range-based
/// "for" statement for iterating all elements without the last in a forward
/// order. It performs a check whether the container is empty.
///
/// Example:
///
///   std::vector<int> v = ...;
///   for (int i : base::IterateWithoutLast(v)) {
///     // iterates through v front to --back
///   }
///
/// The signature avoids binding to temporaries, see the remark in {Reversed}.
pub unsafe fn iterate_without_last_op_index_iterator(
    t: Ptr<iterator_range<OpIndexIterator>>,
) -> iterator_range<OpIndexIterator> {
    // DCHECK_NE(std::begin(t), std::end(t));
    let new_end = end_mut_iterator_range(t);
    make_iterator_range(begin_mut_iterator_range(t), *new_end.dec())
}

pub unsafe fn iterate_without_last_operation(
    t: Ptr<iterator_range<OperationIterator>>,
) -> iterator_range<OperationIterator> {
    // DCHECK_NE(std::begin(t), std::end(t));
    let new_end = end_mut_iterator_range(t);
    make_iterator_range(begin_mut_iterator_range(t), *new_end.dec())
}

/// {iterate_without_first} returns a container adapter usable in a range-based
/// "for" statement for iterating all elements without the first in a forward
/// order. It performs a check whether the container is empty.
pub unsafe fn iterate_without_first(
    t: Ptr<ZoneVector<DeferredCommandsEntry>>,
) -> iterator_range<Ptr<DeferredCommandsEntry>> {
    // DCHECK_NE(std::begin(t), std::end(t));
    let mut new_begin = begin_mut_deferred_commands_entry(t);
    new_begin = new_begin.add(1);
    make_iterator_range(new_begin, end_mut_zone_vector(t))
}

impl IncClosure<Ptr<MapRef>, Ptr<OptionalObjectRef>> {
    #[inline]
    pub unsafe fn call(&self, iterators: Ptr<Ptr<MapRef>>, iterators_2: Ptr<Ptr<OptionalObjectRef>>) {
        *iterators.m() = (*iterators).add(1);
        *iterators_2.m() = (*iterators_2).add(1);
    }
}

impl IncClosureBlock {
    #[inline]
    pub unsafe fn call(
        &self,
        iterators: Ptr<__tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>>,
        iterators_2: Ptr<Ptr<Ptr<Block>>>,
    ) {
        iterators.inc();
        *iterators_2.m() = (*iterators_2).add(1);
    }
}

impl TupleIteratorMapRef {
    #[inline]
    pub unsafe fn deref(&self) -> tuple_2<Ptr<MapRef>, Ptr<OptionalObjectRef>> {
        apply_map_ref(
            Ptr::to(&mut DerefClosure::<Ptr<MapRef>, Ptr<OptionalObjectRef>> { _empty: 0, _of: PhantomData }),
            self.its.p(),
        )
    }

    #[inline]
    pub unsafe fn not_equal_impl(&self, other: Ptr<Self>, p2: integer_sequence_2<usize>) -> bool {
        *get_copy_ptr_0(self.its.p()) != *get_copy_ptr_0(other.its.p())
            || *get_copy_ptr_1(self.its.p()) != *get_copy_ptr_1(other.its.p())
    }
}

impl TupleIteratorBlock {
    #[inline]
    pub unsafe fn deref(&self) -> tuple_2<Ptr<Ptr<Block>>, Ptr<Ptr<Block>>> {
        apply_block(Ptr::to(&mut DerefClosureBlock { _empty: 0, _of: PhantomData }), self.its.p())
    }

    #[inline]
    pub unsafe fn not_equal_impl(&self, other: Ptr<Self>, p2: integer_sequence_2<usize>) -> bool {
        ne_tree_const_iterator(
            *get_copy_block_tree_const_iterator_0(self.its.p()),
            *get_copy_block_tree_const_iterator_0(other.its.p()),
        ) || *get_copy_block_tree_const_iterator_1(self.its.p()) != *get_copy_block_tree_const_iterator_1(other.its.p())
    }
}

impl DerefClosure<Ptr<MapRef>, Ptr<OptionalObjectRef>> {
    #[inline]
    pub unsafe fn call(
        &self,
        this_iterators: Ptr<MapRef>,
        this_iterators_2: Ptr<OptionalObjectRef>,
    ) -> tuple_2<Ptr<MapRef>, Ptr<OptionalObjectRef>> {
        tuple_2::new(this_iterators, this_iterators_2)
    }
}

impl DerefClosureBlock {
    #[inline]
    pub unsafe fn call(
        &self,
        this_iterators: Ptr<__tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>>,
        this_iterators_2: Ptr<Ptr<Block>>,
    ) -> tuple_2<Ptr<Ptr<Block>>, Ptr<Ptr<Block>>> {
        tuple_2::new((*this_iterators).deref(), this_iterators_2)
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
    containers: Ptr<ZoneVector<MapRef>>,
    containers_2: Ptr<ZoneVector<OptionalObjectRef>>,
) -> iterator_range<TupleIteratorMapRef> {
    make_iterator_range(
        TupleIteratorMapRef::new(containers.begin(), containers_2.begin()),
        TupleIteratorMapRef::new(containers.end(), containers_2.end()),
    )
}

pub unsafe fn zip_block(
    containers: Ptr<ZoneSetBlock>,
    containers_2: Ptr<ZoneVector<Ptr<Block>>>,
) -> iterator_range<TupleIteratorBlock> {
    make_iterator_range(
        TupleIteratorBlock::new(SetBlock::begin_mut(&*containers), containers_2.begin_mut()),
        TupleIteratorBlock::new(SetBlock::end_mut(&*containers), containers_2.end_mut()),
    )
}
