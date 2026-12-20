// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::__iterator::access::{__Cr_begin_T_35_944f9, __Cr_end_T_50_197eb, __Cr_end_T_50_3c7cd};
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_const_Block_ptr_9e07};
use crate::lib::__utility::integer_sequence::__Cr_integer_sequence_9525d;
use crate::lib::set::set_const_Block_ptr_0a45;
use crate::lib::tuple::{
    tuple_208d, tuple_Block_ptr_ref_Block_ptr_ref, tuple_MapRef_ref_OptionalObjectRef_ref, tuple_const_MapRef_ptr_e1c7,
};
use crate::src::base::iterator::{
    TupleIterator, TupleIterator_const_MapRef_ptr_33e1, TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda,
    TupleIterator_const_MapRef_ptr_33e1_op_inc_Lambda, TupleIterator_op_deref_Lambda, TupleIterator_op_inc_Lambda,
    iterator_range, iterator_range_4f37, make_iterator_range,
};
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::reglist_base::{RegListBase, RegListBase_ReverseIterator};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::backend::instruction::InstructionBlock;
use crate::src::compiler::heap_refs::{MapRef, ObjectRef, OptionalRef};
use crate::src::compiler::turboshaft::graph::{Block, Graph_OpIndexIterator, Graph_OperationIterator};
use crate::src::copies::lib::__iterator::access::begin_ZoneVector_Entry;
use crate::src::copies::lib::__iterator::reverse_access::{
    rbegin_Graph, rbegin_RegListBase_Register, rbegin_SmallVector_Move_16, rbegin_UniqueArray_ValueType,
    rbegin_ZoneVector_InstructionBlock_ptr, rbegin_c40c, rbegin_f4f1, rend_09ac, rend_142a, rend_Graph,
    rend_RegListBase_Register, rend_SmallVector_Move_16, rend_UniqueArray_ValueType,
    rend_ZoneVector_InstructionBlock_ptr,
};
use crate::src::copies::lib::tuple::{
    apply_Lambda_0c81, apply_Lambda_38b3, apply_Lambda_ac2a, apply_Lambda_e1df, get_0_3906, get_0_db43, get_1_778c,
    get_1_a6d4,
};
use crate::src::interpreter::bytecode_generator::BytecodeGenerator_ControlScope_DeferredCommands_Entry;
use crate::src::maglev::maglev_assembler::RepeatIterator_Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilder_Move;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneSet_const_Block_ptr_BlockCmp, ZoneVector};

/// {Reversed} returns a container adapter usable in a range-based "for"
/// statement for iterating a reversible container in reverse order.
///
/// Example:
///
///   std::vector<int> v = ...;
///   for (int i : base::Reversed(v)) {
///     // iterates through v from back to front
///   }
///
/// The signature avoids binding to temporaries (T&& / const T&) on purpose. The
/// lifetime of a temporary would not extend to a range-based for loop using it.
pub unsafe fn Reversed_const_SmallVector_Move_16(
    t: *const base_SmallVector_fb147<ExceptionHandlerTrampolineBuilder_Move, 16>,
) -> iterator_range<reverse_iterator<*mut ExceptionHandlerTrampolineBuilder_Move>> {
    make_iterator_range::<reverse_iterator<*mut ExceptionHandlerTrampolineBuilder_Move>>(
        rbegin_SmallVector_Move_16(t),
        rend_SmallVector_Move_16(t),
    )
}

pub unsafe fn Reversed_302a(
    t: *const ZoneVector<*mut InstructionBlock>,
) -> iterator_range<reverse_iterator<*const *mut InstructionBlock>> {
    make_iterator_range::<reverse_iterator<*const *mut InstructionBlock>>(
        rbegin_ZoneVector_InstructionBlock_ptr(t),
        rend_ZoneVector_InstructionBlock_ptr(t),
    )
}

pub unsafe fn Reversed_UniqueArray_ValueType(
    t: *mut UniqueArray<ValueType>,
) -> iterator_range<reverse_iterator<*mut ValueType>> {
    make_iterator_range::<reverse_iterator<*mut ValueType>>(
        rbegin_UniqueArray_ValueType(t),
        rend_UniqueArray_ValueType(t),
    )
}

pub unsafe fn Reversed_b0fc(
    t: iterator_range<RepeatIterator_Register>,
) -> iterator_range<reverse_iterator<RepeatIterator_Register>> {
    make_iterator_range::<reverse_iterator<RepeatIterator_Register>>(rbegin_f4f1(t), rend_09ac(t))
}

pub unsafe fn Reversed_RegListBase_Register(
    t: RegListBase<Register>,
) -> iterator_range<RegListBase_ReverseIterator<Register>> {
    make_iterator_range::<RegListBase_ReverseIterator<Register>>(
        rbegin_RegListBase_Register(t),
        rend_RegListBase_Register(t),
    )
}

pub unsafe fn Reversed_970c(
    t: *mut SmallZoneVector<LiftoffVarState, 16>,
) -> iterator_range<reverse_iterator<*mut LiftoffVarState>> {
    make_iterator_range::<reverse_iterator<*mut LiftoffVarState>>(rbegin_c40c(t), rend_142a(t))
}

pub unsafe fn Reversed_Graph(t: *mut Graph) -> iterator_range<reverse_iterator<*const *mut BasicBlock>> {
    make_iterator_range::<reverse_iterator<*const *mut BasicBlock>>(rbegin_Graph(t), rend_Graph(t))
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
pub unsafe fn IterateWithoutLast_iterator_range_OpIndexIterator(
    t: *mut iterator_range<Graph_OpIndexIterator>,
) -> iterator_range<Graph_OpIndexIterator> {
    let mut new_end = __Cr_end_T_50_3c7cd::<Graph_OpIndexIterator>(t);
    make_iterator_range::<Graph_OpIndexIterator>(
        __Cr_begin_T_35_944f9::<Graph_OpIndexIterator>(t),
        *Graph_OpIndexIterator::op_dec(&raw mut new_end),
    )
}

pub unsafe fn IterateWithoutLast_0203(
    t: *mut iterator_range<Graph_OperationIterator<*const crate::src::compiler::turboshaft::graph::Graph>>,
) -> iterator_range<Graph_OperationIterator<*const crate::src::compiler::turboshaft::graph::Graph>> {
    let mut new_end =
        __Cr_end_T_50_3c7cd::<Graph_OperationIterator<*const crate::src::compiler::turboshaft::graph::Graph>>(t);
    make_iterator_range::<Graph_OperationIterator<*const crate::src::compiler::turboshaft::graph::Graph>>(
        __Cr_begin_T_35_944f9::<Graph_OperationIterator<*const crate::src::compiler::turboshaft::graph::Graph>>(t),
        *Graph_OperationIterator::<*const crate::src::compiler::turboshaft::graph::Graph>::turboshaft_op_dec_9baa0(
            &raw mut new_end,
        ),
    )
}

pub unsafe fn IterateWithoutLast_OpIndexIterator(
    t: *const iterator_range<Graph_OpIndexIterator>,
) -> iterator_range<Graph_OpIndexIterator> {
    let mut range_copy = iterator_range::<Graph_OpIndexIterator>::new_T(
        iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(t),
        iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(t),
    );
    IterateWithoutLast_iterator_range_OpIndexIterator(&raw mut range_copy)
}

pub unsafe fn IterateWithoutLast_9368(
    t: *const iterator_range<Graph_OperationIterator<*const crate::src::compiler::turboshaft::graph::Graph>>,
) -> iterator_range<Graph_OperationIterator<*const crate::src::compiler::turboshaft::graph::Graph>> {
    let mut range_copy = iterator_range::<Graph_OperationIterator<*const crate::src::compiler::turboshaft::graph::Graph>>::new_T(iterator_range::<Graph_OperationIterator<*const crate::src::compiler::turboshaft::graph::Graph>>::base_begin_const_1eae7(t), iterator_range::<Graph_OperationIterator<*const crate::src::compiler::turboshaft::graph::Graph>>::base_end_const_5cd47(t));
    IterateWithoutLast_0203(&raw mut range_copy)
}

/// {IterateWithoutFirst} returns a container adapter usable in a range-based
/// "for" statement for iterating all elements without the first in a forward
/// order. It performs a check whether the container is empty.
pub unsafe fn IterateWithoutFirst_ZoneVector_Entry(
    t: *mut ZoneVector<BytecodeGenerator_ControlScope_DeferredCommands_Entry>,
) -> iterator_range<*mut BytecodeGenerator_ControlScope_DeferredCommands_Entry> {
    let mut new_begin = begin_ZoneVector_Entry(t);
    new_begin = new_begin.add(1);
    make_iterator_range::<*mut BytecodeGenerator_ControlScope_DeferredCommands_Entry>(
        new_begin,
        __Cr_end_T_50_197eb::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>(t),
    )
}

impl TupleIterator_const_MapRef_ptr_33e1 {
    #[inline]
    pub unsafe fn new(its: *const MapRef, its_2: *const OptionalRef<ObjectRef>) -> Self {
        Self { its_: tuple_const_MapRef_ptr_e1c7::new_MapRef_ptr_ref_1068(its, its_2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn base_op_inc_4a4e6(this: *mut Self) -> *mut Self {
        apply_Lambda_e1df(
            &mut TupleIterator_const_MapRef_ptr_33e1_op_inc_Lambda { _empty: 0, _of: std::marker::PhantomData },
            &raw mut (*this).its_,
        );
        this
    }

    #[inline]
    pub unsafe fn op_ne_bc55(this: *const Self, other: *const Self) -> bool {
        Self::not_equal_impl_90ae(
            this,
            other,
            __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn base_op_deref_const_d3b7e(this: *const Self) -> tuple_MapRef_ref_OptionalObjectRef_ref {
        apply_Lambda_0c81(
            &mut TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda { _empty: 0, _of: std::marker::PhantomData },
            &raw const (*this).its_,
        )
    }

    #[inline]
    pub unsafe fn not_equal_impl_90ae(
        this: *const Self,
        other: *const Self,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> bool {
        *get_0_db43(&raw const (*this).its_) != *get_0_db43(&raw const (*other).its_)
            || *get_1_778c(&raw const (*this).its_) != *get_1_778c(&raw const (*other).its_)
    }
}

impl TupleIterator<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block> {
    #[inline]
    pub unsafe fn new___tree_const_iterator_const_Block_ptr_9e07(
        its: __tree_const_iterator_const_Block_ptr_9e07,
        its_2: *mut *mut Block,
    ) -> Self {
        Self { its_: tuple_208d::new_74be(its, its_2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn base_op_inc_66cb5(this: *mut Self) -> *mut Self {
        apply_Lambda_38b3(
            &mut TupleIterator_op_inc_Lambda::<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).its_,
        );
        this
    }

    #[inline]
    pub unsafe fn op_ne_b94a(this: *const Self, other: *const Self) -> bool {
        Self::not_equal_impl_421b(
            this,
            other,
            __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn base_op_deref_const_c5fcb(this: *const Self) -> tuple_Block_ptr_ref_Block_ptr_ref {
        apply_Lambda_ac2a(
            &mut TupleIterator_op_deref_Lambda::<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            &raw const (*this).its_,
        )
    }

    #[inline]
    pub unsafe fn not_equal_impl_421b(
        this: *const Self,
        other: *const Self,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> bool {
        __Cr_op_ne_T_T_76893::<*const Block, __Cr___tree_node_c55ed<*const Block, *const Block>>(
            *get_0_3906(&raw const (*this).its_),
            *get_0_3906(&raw const (*other).its_),
        ) || *get_1_a6d4(&raw const (*this).its_) != *get_1_a6d4(&raw const (*other).its_)
    }
}

impl TupleIterator_const_MapRef_ptr_33e1_op_inc_Lambda {
    #[inline]
    pub unsafe fn call_const_MapRef_ptr_b8a1(
        this: *const Self,
        iterators: *mut *const MapRef,
        iterators_2: *mut *const OptionalRef<ObjectRef>,
    ) {
        *iterators = (*iterators).add(1);
        *iterators_2 = (*iterators_2).add(1);
    }
}

impl TupleIterator_op_inc_Lambda<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block> {
    #[inline]
    pub unsafe fn call_4f08(
        this: *const Self,
        iterators: *mut __tree_const_iterator_const_Block_ptr_9e07,
        iterators_2: *mut *mut *mut Block,
    ) {
        __tree_const_iterator_const_Block_ptr_9e07::op_inc(iterators);
        *iterators_2 = (*iterators_2).add(1);
    }
}

impl TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda {
    #[inline]
    pub unsafe fn call_const_MapRef_ptr_57b5(
        this: *const Self,
        this_iterators: *const MapRef,
        this_iterators_2: *const OptionalRef<ObjectRef>,
    ) -> tuple_MapRef_ref_OptionalObjectRef_ref {
        tuple_MapRef_ref_OptionalObjectRef_ref::new__And_0_MapRef_ref(this_iterators, this_iterators_2)
    }
}

impl TupleIterator_op_deref_Lambda<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block> {
    #[inline]
    pub unsafe fn call_5e10(
        this: *const Self,
        this_iterators: *const __tree_const_iterator_const_Block_ptr_9e07,
        this_iterators_2: *mut *mut Block,
    ) -> tuple_Block_ptr_ref_Block_ptr_ref {
        tuple_Block_ptr_ref_Block_ptr_ref::new__And_0_Block_ptr_ref_Block_ptr_ref_596(
            __tree_const_iterator_const_Block_ptr_9e07::__Cr_op_deref_const_5e1ef(this_iterators),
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
pub unsafe fn zip_1200(
    containers: *const ZoneVector<MapRef>,
    containers_2: *const ZoneVector<OptionalRef<ObjectRef>>,
) -> iterator_range<TupleIterator_const_MapRef_ptr_33e1> {
    make_iterator_range::<TupleIterator_const_MapRef_ptr_33e1>(
        TupleIterator_const_MapRef_ptr_33e1::new(
            ZoneVector::<MapRef>::begin_const(containers),
            ZoneVector::<OptionalRef<ObjectRef>>::begin_const(containers_2),
        ),
        TupleIterator_const_MapRef_ptr_33e1::new(
            ZoneVector::<MapRef>::end_const(containers),
            ZoneVector::<OptionalRef<ObjectRef>>::end_const(containers_2),
        ),
    )
}

pub unsafe fn zip_0729(
    containers: *mut ZoneSet_const_Block_ptr_BlockCmp,
    containers_2: *mut ZoneVector<*mut Block>,
) -> iterator_range_4f37 {
    make_iterator_range::<TupleIterator<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block>>(<TupleIterator<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block>>::new___tree_const_iterator_const_Block_ptr_9e07(set_const_Block_ptr_0a45::__Cr_begin_7a6e7::<__Cr___tree_node_c55ed<*const Block, *const Block>>(containers as *mut set_const_Block_ptr_0a45), ZoneVector::<*mut Block>::begin(containers_2)), <TupleIterator<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block>>::new___tree_const_iterator_const_Block_ptr_9e07(set_const_Block_ptr_0a45::__Cr_end_fab3b::<__Cr___tree_node_c55ed<*const Block, *const Block>>(containers as *mut set_const_Block_ptr_0a45), ZoneVector::<*mut Block>::end(containers_2)))
}
