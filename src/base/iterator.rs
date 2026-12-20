// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::reverse_access::{
    __Cr_rbegin_T_50_96cbd, __Cr_rbegin_T_50_aab0b, __Cr_rbegin_T_57_94589, __Cr_rbegin_T_57_e4473,
    __Cr_rbegin_T_57_e764d, __Cr_rend_T_64_7f7bb, __Cr_rend_T_64_e8be5, __Cr_rend_T_71_29dd7, __Cr_rend_T_71_52f89,
    __Cr_rend_T_71_a28af, rbegin, rend,
};
use crate::lib::__iterator::reverse_iterator::{make_reverse_iterator, reverse_iterator};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::{__Cr___tree_16ad7, __Cr___tree_node_51565, __tree_const_iterator};
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_i32};
use crate::lib::map::__map_iterator;
use crate::lib::set::set;
use crate::lib::tuple::__Cr_tuple_273e7;
#[cfg(feature = "torque_base")]
use crate::lib::__tree::__tree_iterator_a6cf;
#[cfg(feature = "torque_base")]
use crate::src::torque::types::Type;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
#[cfg(feature = "v8")]
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
#[cfg(feature = "v8")]
use crate::lib::__iterator::reverse_access::{
    __Cr_rbegin_T_50_4b6e1, __Cr_rbegin_T_50_a94bd, __Cr_rbegin_T_50_e47e1, __Cr_rbegin_T_57_d514f,
    __Cr_rend_T_64_be621, __Cr_rend_T_64_e88bb, __Cr_rend_T_64_fcc33, __Cr_rend_T_71_110b1, rbegin_Vector_LogEntry_ref,
    rbegin_set_Segment_ref, rend_Vector_LogEntry_ref, rend_set_Segment_ref,
};
#[cfg(feature = "v8")]
use crate::lib::__ranges::transform_view::transform_view___iterator;
#[cfg(feature = "v8")]
use crate::lib::__tree::__tree_const_iterator_const_Block_ptr_9e07;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::base_SmallVector_fb147;
#[cfg(feature = "v8")]
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
#[cfg(feature = "v8")]
use crate::src::codegen::reglist_base::{RegListBase, RegListBase_ReverseIterator};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::{MapRef, ObjectRef, OptionalRef};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OperationIterator};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MapMaskAndOr;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTable_LogEntry, SnapshotTable_SnapshotData};
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::{__tuple_impl_0cb7, __tuple_impl_1d8b};
#[cfg(feature = "v8")]
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{
    CallBuiltin_stack_args_Lambda, CallWithSpread_args_no_spread_Lambda, ConstructWithSpread_args_no_spread_Lambda,
    ValueNode,
};
#[cfg(feature = "v8")]
use crate::src::profiler::profile_generator::{CodeEntry, CodeEntryAndPosition};
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_Segment;
#[cfg(feature = "v8")]
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;

/// The intention of the base::iterator_range class is to encapsulate two
/// iterators so that the range defined by the iterators can be used like
/// a regular STL container (actually only a subset of the full container
/// functionality is available usually).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range<ForwardIterator> {
    pub begin_: ForwardIterator,
    pub end_: ForwardIterator,
}

#[cfg(feature = "torque_base")]
pub type iterator_range_150e = iterator_range<reverse_iterator<__map_iterator<__tree_iterator_a6cf>>>;

#[cfg(feature = "v8")]
pub type iterator_range_c957 = iterator_range<reverse_iterator<__wrap_iter<*const CodeEntryAndPosition>>>;

#[cfg(feature = "v8")]
pub type iterator_range_ef21 = iterator_range<reverse_iterator<__wrap_iter<*const VirtualMemory>>>;

#[cfg(feature = "torque_base")]
pub type iterator_range_6e64 = iterator_range<reverse_iterator<__wrap_iter<*const *const Type>>>;

#[cfg(feature = "unittests")]
pub type iterator_range_74a1 = iterator_range<reverse_iterator<__wrap_iter<*mut Block>>>;

pub type iterator_range_eabe = iterator_range<reverse_iterator<__wrap_iter<*mut vector_i32>>>;

#[cfg(feature = "v8")]
pub type iterator_range_b42b =
    iterator_range<reverse_iterator<__wrap_iter<*mut ScriptCompiler_FlexibleExternalSourceStream_Chunk>>>;

#[cfg(feature = "v8")]
pub type iterator_range_2f0d = iterator_range<reverse_iterator<__wrap_iter<*const *mut CodeEntry>>>;

#[cfg(feature = "v8")]
pub type iterator_range_735a =
    iterator_range<reverse_iterator<__wrap_iter<*mut DebugEvaluate_ContextBuilder_ContextChainElement>>>;

#[cfg(feature = "v8")]
pub type base_iterator_range_reverse_iterator___iterator_0_88a41 =
    iterator_range<reverse_iterator<transform_view___iterator<CallBuiltin_stack_args_Lambda>>>;

#[cfg(feature = "v8")]
pub type base_iterator_range_reverse_iterator___iterator_0_a78be =
    iterator_range<reverse_iterator<transform_view___iterator<CallWithSpread_args_no_spread_Lambda>>>;

#[cfg(feature = "v8")]
pub type base_iterator_range_reverse_iterator___iterator_0_c7bb1 =
    iterator_range<reverse_iterator<transform_view___iterator<ConstructWithSpread_args_no_spread_Lambda>>>;

#[cfg(feature = "v8")]
pub type iterator_range_9d61 =
    iterator_range<reverse_iterator<DerefPtrIterator<*const crate::src::compiler::turboshaft::graph::Block>>>;

#[cfg(feature = "v8")]
pub type iterator_range_7dfb =
    iterator_range<reverse_iterator<DerefPtrIterator<*mut crate::src::compiler::turboshaft::graph::Block>>>;

#[cfg(feature = "v8")]
pub type iterator_range_91e4 = iterator_range<reverse_iterator<Graph_OperationIterator<*const Graph>>>;

#[cfg(feature = "v8")]
pub type iterator_range_94fc = iterator_range<reverse_iterator<Graph_OperationIterator<*mut Graph>>>;

#[cfg(feature = "v8")]
pub type base_iterator_range_reverse_iterator_LogEntry_ptr_3ba04 =
    iterator_range<reverse_iterator<*mut SnapshotTable_LogEntry<bool>>>;

#[cfg(feature = "v8")]
pub type iterator_range_3a20 = iterator_range<reverse_iterator<*mut *mut SnapshotTable_SnapshotData<bool>>>;

#[cfg(feature = "v8")]
pub type base_iterator_range_reverse_iterator_LogEntry_ptr_d5fb4 =
    iterator_range<reverse_iterator<*mut SnapshotTable_LogEntry<*const ValueNode>>>;

#[cfg(feature = "v8")]
pub type iterator_range_a982 = iterator_range<reverse_iterator<*mut *mut SnapshotTable_SnapshotData<*const ValueNode>>>;

#[cfg(feature = "unittests")]
pub type iterator_range_9fe2 = iterator_range<reverse_iterator<*mut *mut SnapshotTable_SnapshotData<i32>>>;

#[cfg(feature = "v8")]
pub type base_iterator_range_reverse_iterator_LogEntry_ptr_989eb =
    iterator_range<reverse_iterator<*mut SnapshotTable_LogEntry<MapMaskAndOr>>>;

#[cfg(feature = "v8")]
pub type iterator_range_d6e6 = iterator_range<reverse_iterator<*mut *mut SnapshotTable_SnapshotData<MapMaskAndOr>>>;

#[cfg(feature = "v8")]
pub type base_iterator_range_reverse_iterator_LogEntry_ptr_c27f8 =
    iterator_range<reverse_iterator<*mut SnapshotTable_LogEntry<crate::src::compiler::turboshaft::types::Type>>>;

#[cfg(feature = "v8")]
pub type iterator_range_7bd9 = iterator_range<
    reverse_iterator<*mut *mut SnapshotTable_SnapshotData<crate::src::compiler::turboshaft::types::Type>>,
>;

#[cfg(feature = "v8")]
pub type base_iterator_range_reverse_iterator_LogEntry_ptr_4318e =
    iterator_range<reverse_iterator<*mut SnapshotTable_LogEntry<*mut ValueNode>>>;

#[cfg(feature = "v8")]
pub type iterator_range_6b99 = iterator_range<reverse_iterator<*mut *mut SnapshotTable_SnapshotData<*mut ValueNode>>>;

#[cfg(feature = "v8")]
pub type base_iterator_range_reverse_iterator_LogEntry_ptr_c3e88 =
    iterator_range<reverse_iterator<*mut SnapshotTable_LogEntry<ValueType>>>;

#[cfg(feature = "v8")]
pub type iterator_range_27a2 = iterator_range<reverse_iterator<*mut *mut SnapshotTable_SnapshotData<ValueType>>>;

#[cfg(feature = "v8")]
pub type iterator_range_4f37 = iterator_range<
    TupleIterator<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut crate::src::compiler::turboshaft::graph::Block>,
>;

impl<ForwardIterator: Copy> iterator_range<ForwardIterator> {
    #[inline]
    pub unsafe fn new_T(begin: ForwardIterator, end: ForwardIterator) -> Self { Self { begin_: begin, end_: end } }

    #[inline]
    pub unsafe fn base_begin_const_9c209(self) -> ForwardIterator { self.begin_ }

    #[inline]
    pub unsafe fn base_begin_const_1eae7(this: *const Self) -> ForwardIterator { (*this).begin_ }

    #[inline]
    pub unsafe fn base_end_const_3780d(self) -> ForwardIterator { self.end_ }

    #[inline]
    pub unsafe fn base_end_const_5cd47(this: *const Self) -> ForwardIterator { (*this).end_ }

    #[inline]
    pub unsafe fn base_cbegin_const_e53cf(self) -> ForwardIterator { self.begin_ }

    #[inline]
    pub unsafe fn base_cend_const_67a27(self) -> ForwardIterator { self.end_ }

    #[inline]
    pub unsafe fn base_rbegin_const_a117b(this: *const Self) -> reverse_iterator<ForwardIterator> {
        make_reverse_iterator::<ForwardIterator>((*this).end_)
    }

    #[inline]
    pub unsafe fn base_rbegin_const_841eb(self) -> reverse_iterator<ForwardIterator> {
        make_reverse_iterator::<ForwardIterator>(self.end_)
    }

    #[inline]
    pub unsafe fn base_rend_const_5328d(this: *const Self) -> reverse_iterator<ForwardIterator> {
        make_reverse_iterator::<ForwardIterator>((*this).begin_)
    }

    #[inline]
    pub unsafe fn base_rend_const_4ca6f(self) -> reverse_iterator<ForwardIterator> {
        make_reverse_iterator::<ForwardIterator>(self.begin_)
    }
}

impl<T: Copy> iterator_range<*mut T> {
    #[inline]
    pub unsafe fn base_empty_const_5835f(self) -> bool {
        self.base_cbegin_const_e53cf() == self.base_cend_const_67a27()
    }

    #[inline]
    pub unsafe fn base_size_const_87d69(self) -> isize {
        rt::ptr_diff(self.base_cend_const_67a27(), self.base_cbegin_const_e53cf())
    }
}

pub unsafe fn make_iterator_range<ForwardIterator: Copy>(
    begin: ForwardIterator,
    end: ForwardIterator,
) -> iterator_range<ForwardIterator> {
    iterator_range::<ForwardIterator>::new_T(begin, end)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerefPtrIterator<T> {
    pub ptr: *const T,
}

impl<T: Copy> DerefPtrIterator<T> {
    #[inline]
    pub unsafe fn new(ptr: *const T) -> Self { Self { ptr } }

    #[inline]
    pub unsafe fn op_deref(self) -> T { *self.ptr }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).ptr = (*this).ptr.add(1);
        this
    }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).ptr = (*this).ptr.sub(1);
        this
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.ptr == other.ptr }
}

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
pub unsafe fn base_Reversed_T_104_62a3b<T: Copy>(
    t: *const __Cr_vector_a38e9<T, allocator<T>>,
) -> iterator_range<reverse_iterator<__wrap_iter<*const T>>> {
    make_iterator_range::<reverse_iterator<__wrap_iter<*const T>>>(
        __Cr_rbegin_T_57_e4473::<T>(t),
        __Cr_rend_T_71_52f89::<T>(t),
    )
}

#[cfg(feature = "v8")]
pub unsafe fn base_Reversed_T_104_8ff35<T: Copy>(t: RegListBase<T>) -> iterator_range<RegListBase_ReverseIterator<T>> {
    make_iterator_range::<RegListBase_ReverseIterator<T>>(__Cr_rbegin_T_57_d514f::<T>(t), __Cr_rend_T_71_110b1::<T>(t))
}

pub unsafe fn base_Reversed_T_104_367cd<T: Copy>(t: *const [T; 6]) -> iterator_range<reverse_iterator<*const T>> {
    make_iterator_range::<reverse_iterator<*const T>>(rbegin::<T>(t), rend::<T>(t))
}

#[cfg(feature = "v8")]
pub unsafe fn Reversed_set_Segment_ref<T: Copy, const N: usize>(
    t: *mut set<
        SegmentedTable_Segment<T, N>,
        __Cr_less_755af<SegmentedTable_Segment<T, N>>,
        allocator<SegmentedTable_Segment<T, N>>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >,
    >,
) -> iterator_range<
    reverse_iterator<
        __tree_const_iterator<SegmentedTable_Segment<T, N>, *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>>>,
    >,
> {
    make_iterator_range::<
        reverse_iterator<
            __tree_const_iterator<
                SegmentedTable_Segment<T, N>,
                *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>>,
            >,
        >,
    >(rbegin_set_Segment_ref::<T, N>(t), rend_set_Segment_ref::<T, N>(t))
}

pub unsafe fn base_Reversed_T_104_3096f<T: Copy>(
    t: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> iterator_range<reverse_iterator<__wrap_iter<*mut T>>> {
    make_iterator_range::<reverse_iterator<__wrap_iter<*mut T>>>(
        __Cr_rbegin_T_50_96cbd::<T>(t),
        __Cr_rend_T_64_7f7bb::<T>(t),
    )
}

#[cfg(feature = "v8")]
pub unsafe fn base_Reversed_T_104_473a1<T: Copy, const N: usize, const M: usize>(
    t: *mut base_SmallVector_fb147<T, N, M>,
) -> iterator_range<reverse_iterator<*mut T>> {
    make_iterator_range::<reverse_iterator<*mut T>>(
        __Cr_rbegin_T_50_4b6e1::<T, N, M>(t),
        __Cr_rend_T_64_be621::<T, N, M>(t),
    )
}

#[cfg(feature = "v8")]
pub unsafe fn base_Reversed_T_104_58065<T: Copy>(
    t: base_Vector_d161b<T>,
) -> iterator_range<reverse_iterator<*const T>> {
    make_iterator_range::<reverse_iterator<*const T>>(__Cr_rbegin_T_50_e47e1::<T>(t), __Cr_rend_T_64_fcc33::<T>(t))
}

#[cfg(feature = "v8")]
pub unsafe fn Reversed_Vector_LogEntry_ref<T: Copy, U: Copy, V: Copy>(
    t: base_Vector_02473<SnapshotTable_LogEntry<T, U, V>>,
) -> iterator_range<reverse_iterator<*mut SnapshotTable_LogEntry<T, U, V>>> {
    make_iterator_range::<reverse_iterator<*mut SnapshotTable_LogEntry<T, U, V>>>(
        rbegin_Vector_LogEntry_ref::<T, U, V>(t),
        rend_Vector_LogEntry_ref::<T, U, V>(t),
    )
}

pub unsafe fn base_Reversed_T_104_278d1<T: Copy>(t: *mut iterator_range<T>) -> iterator_range<reverse_iterator<T>> {
    make_iterator_range::<reverse_iterator<T>>(__Cr_rbegin_T_50_aab0b::<T>(t), __Cr_rend_T_64_e8be5::<T>(t))
}

#[cfg(feature = "v8")]
pub unsafe fn base_Reversed_T_104_4e1c9<T: Copy>(t: *mut ZoneVector<T>) -> iterator_range<reverse_iterator<*mut T>> {
    make_iterator_range::<reverse_iterator<*mut T>>(__Cr_rbegin_T_50_a94bd::<T>(t), __Cr_rend_T_64_e88bb::<T>(t))
}

/// This overload of `Reversed` is safe even when the argument is a temporary,
/// because we rely on the wrapped iterators instead of the `iterator_range`
/// object itself.
pub unsafe fn base_Reversed_T_112_7f517<T: Copy>(
    t: iterator_range<DerefPtrIterator<T>>,
) -> iterator_range<reverse_iterator<DerefPtrIterator<T>>> {
    make_iterator_range::<reverse_iterator<DerefPtrIterator<T>>>(
        __Cr_rbegin_T_57_94589::<T>(t),
        __Cr_rend_T_71_a28af::<T>(t),
    )
}

pub unsafe fn base_Reversed_T_112_9e7f9<T: Copy>(t: *const iterator_range<T>) -> iterator_range<reverse_iterator<T>> {
    make_iterator_range::<reverse_iterator<T>>(__Cr_rbegin_T_57_e764d::<T>(t), __Cr_rend_T_71_29dd7::<T>(t))
}

/// TupleIterator is an iterator wrapping around multiple iterators. It is use by
/// the `zip` function below to iterate over multiple containers at once.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIterator<Iterators0, Iterators1, T = __tuple_impl_1d8b> {
    pub its_: __Cr_tuple_273e7<Iterators0, Iterators1, T>,
    pub _of: std::marker::PhantomData<(Iterators0, Iterators1)>,
}

#[cfg(feature = "v8")]
pub type TupleIterator_const_MapRef_ptr_33e1 =
    TupleIterator<*const MapRef, *const OptionalRef<ObjectRef>, __tuple_impl_0cb7>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIterator_op_inc_Lambda<Iterators0, Iterators1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Iterators0, Iterators1)>,
}

#[cfg(feature = "v8")]
pub type TupleIterator_const_MapRef_ptr_33e1_op_inc_Lambda =
    TupleIterator_op_inc_Lambda<*const MapRef, *const OptionalRef<ObjectRef>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIterator_op_deref_Lambda<Iterators0, Iterators1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Iterators0, Iterators1)>,
}

#[cfg(feature = "v8")]
pub type TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda =
    TupleIterator_op_deref_Lambda<*const MapRef, *const OptionalRef<ObjectRef>>;
