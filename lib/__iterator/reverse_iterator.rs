// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_iterator.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__tree::{__Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator};
use crate::lib::__utility::pair::pair;
use crate::lib::string::string;
use crate::src::base::iterator::DerefPtrIterator;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::Builder_Slot;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::Statement;
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::GenericCallable;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::json::JsonValue;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData;
#[cfg(feature = "v8")]
use crate::lib::__ranges::transform_view::{op_eq, transform_view___iterator};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Graph_OperationIterator;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{NoKeyData, SnapshotTable_SnapshotData};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{Input, Node, ValueNode, VarargsNodeTMixin_args_from_to_Lambda};
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(feature = "v8")]
use crate::src::parsing::scanner_character_streams::ChunkedStream_Chunk;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::{SegmentedTable_Segment, SegmentedTable_WriteIterator};
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator<_Iter> {
    pub current: _Iter,
}

#[cfg(feature = "unittests")]
pub type reverse_iterator_e03f = reverse_iterator<__wrap_iter<*const Handle<FixedArray>>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator___wrap_iter_Chunk_ptr_f11b4 =
    reverse_iterator<__wrap_iter<*mut ChunkedStream_Chunk<u8>>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator___wrap_iter_Chunk_ptr_29dde =
    reverse_iterator<__wrap_iter<*mut ChunkedStream_Chunk<u16>>>;

#[cfg(feature = "v8")]
pub type reverse_iterator_80b1 = reverse_iterator<__wrap_iter<*mut Handle<SharedFunctionInfo>>>;

#[cfg(feature = "v8")]
pub type reverse_iterator_pair_i32_Node_ptr_ptr = reverse_iterator<*mut pair<i32, *mut Node>>;

#[cfg(feature = "redline")]
pub type reverse_iterator_pair_Slot_Statement_ptr_ptr = reverse_iterator<*mut pair<Builder_Slot, *mut Statement>>;

pub type reverse_iterator_pair_string_string_ptr = reverse_iterator<*mut pair<string, string>>;

#[cfg(feature = "torque_base")]
pub type reverse_iterator_pair_string_JsonValue_ptr = reverse_iterator<*mut pair<string, JsonValue>>;

pub type reverse_iterator_pair_usize_i32_ptr = reverse_iterator<*mut pair<usize, i32>>;

#[cfg(feature = "torque_base")]
pub type reverse_iterator_b9b8 = reverse_iterator<*mut pair<*mut GenericCallable, string>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_WriteIterator_0a7da =
    reverse_iterator<SegmentedTable_WriteIterator<JSDispatchEntry, 536870912>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_WriteIterator_1bd15 =
    reverse_iterator<SegmentedTable_WriteIterator<TrustedPointerTableEntry, 67108864>>;

#[cfg(feature = "unittests")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 = reverse_iterator<
    *mut *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_91040 =
    reverse_iterator<*mut *mut SnapshotTable_SnapshotData<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_3e168 =
    reverse_iterator<*mut *mut SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 =
    reverse_iterator<*mut *mut SnapshotTable_SnapshotData<i32, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_25127 =
    reverse_iterator<*mut *mut SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_7874d =
    reverse_iterator<*mut *mut SnapshotTable_SnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_367b2 =
    reverse_iterator<*mut *mut SnapshotTable_SnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_123df = reverse_iterator<
    *mut *mut SnapshotTable_SnapshotData<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_65c89 =
    reverse_iterator<*mut *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_539ea =
    reverse_iterator<*mut *mut SnapshotTable_SnapshotData<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_740de =
    reverse_iterator<*mut *mut SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_3a110 =
    reverse_iterator<*mut *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type __Cr_reverse_iterator_SnapshotData_ptr_ptr_d46f9 =
    reverse_iterator<*mut *mut SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

impl<_Iter: Copy> reverse_iterator<_Iter> {
    #[inline]
    pub unsafe fn new(__x: _Iter) -> Self { Self { current: __x } }

    #[inline]
    pub unsafe fn base(self) -> _Iter { self.current }
}

impl<T: Copy> reverse_iterator<*const T> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_6831b(self) -> *const T {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_f7f1b(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl<T: Copy> reverse_iterator<*mut T> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_71233(self) -> *mut T {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_a5871(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_dec_1dfa7(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.add(1);
        this
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize>
    reverse_iterator<
        __tree_const_iterator<
            SegmentedTable_Segment<T, N>,
            *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        >,
    >
{
    #[inline]
    pub unsafe fn __Cr_op_deref_const_72505(self) -> *const SegmentedTable_Segment<T, N> {
        let mut tmp = self.current;
        __tree_const_iterator::<
            SegmentedTable_Segment<T, N>,
            *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        >::__Cr_op_deref_const_d92db(__tree_const_iterator::<
            SegmentedTable_Segment<T, N>,
            *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        >::op_dec(&raw mut tmp))
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_1565f(this: *mut Self) -> *mut Self {
        __tree_const_iterator::<
            SegmentedTable_Segment<T, N>,
            *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        >::op_dec(&raw mut (*this).current);
        this
    }
}

impl<T: Copy> reverse_iterator<__wrap_iter<*mut T>> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_390b9(self) -> *mut T {
        let mut tmp = self.current;
        (*__wrap_iter::<*mut T>::__Cr_op_dec_62b7f(&raw mut tmp)).op_deref()
    }

    #[inline]
    pub unsafe fn __Cr_op_arrow_const_5327f(self) -> *mut T {
        let mut tmp = self.current;
        __wrap_iter::<*mut T>::__Cr_op_dec_62b7f(&raw mut tmp);
        tmp.op_arrow()
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_993af(this: *mut Self) -> *mut Self {
        __wrap_iter::<*mut T>::__Cr_op_dec_62b7f(&raw mut (*this).current);
        this
    }
}

impl<T: Copy> reverse_iterator<__wrap_iter<*const T>> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_74643(self) -> *const T {
        let mut tmp = self.current;
        (*__wrap_iter::<*const T>::__Cr_op_dec_48fad(&raw mut tmp)).op_deref()
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_51e05(this: *mut Self) -> *mut Self {
        __wrap_iter::<*const T>::__Cr_op_dec_48fad(&raw mut (*this).current);
        this
    }
}

#[cfg(feature = "v8")]
impl<const N: usize, T: Copy> reverse_iterator<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<N, T>>> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_c8f8f<const M: usize>(self) -> Input {
        let mut tmp = self.current;
        (*transform_view___iterator::<VarargsNodeTMixin_args_from_to_Lambda<N, T>>::op_dec(&raw mut tmp))
            .ranges_op_deref_const_09d0d::<M>()
    }
}

impl<T: Copy> reverse_iterator<DerefPtrIterator<T>> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_4e8df(self) -> T {
        let mut tmp = self.current;
        (*DerefPtrIterator::<T>::op_dec(&raw mut tmp)).op_deref()
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_8fc9b(this: *mut Self) -> *mut Self {
        DerefPtrIterator::<T>::op_dec(&raw mut (*this).current);
        this
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> reverse_iterator<SegmentedTable_WriteIterator<T, N>> {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_a55fd(self) -> *mut T {
        let mut tmp = self.current;
        SegmentedTable_WriteIterator::<T, N>::op_dec(&raw mut tmp);
        tmp.op_arrow()
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_17453(this: *mut Self) -> *mut Self {
        SegmentedTable_WriteIterator::<T, N>::op_dec(&raw mut (*this).current);
        this
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> reverse_iterator<transform_view___iterator<T>> {
    #[inline]
    pub unsafe fn __Cr_op_inc_607db(this: *mut Self) -> *mut Self {
        transform_view___iterator::<T>::op_dec(&raw mut (*this).current);
        this
    }
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_198_12cd5<T: Copy>(__x: reverse_iterator<*mut T>, __y: reverse_iterator<*mut T>) -> bool {
    __x.base() == __y.base()
}

#[inline]
pub unsafe fn __Cr_op_eq_T_T_198_c4199<T: Copy>(
    __x: reverse_iterator<__wrap_iter<*mut T>>,
    __y: reverse_iterator<__wrap_iter<*mut T>>,
) -> bool {
    __Cr_op_eq_T_T_bc68b::<T>(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne_T_T_222_31f13<T: Copy>(
    __x: reverse_iterator<*const T>,
    __y: reverse_iterator<*const T>,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn __Cr_op_ne_T_T_222_178e3<T: Copy>(__x: reverse_iterator<*mut T>, __y: reverse_iterator<*mut T>) -> bool {
    __x.base() != __y.base()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_op_ne_T_T_222_fef81<T: Copy, const N: usize>(
    __x: reverse_iterator<
        __tree_const_iterator<
            SegmentedTable_Segment<T, N>,
            *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        >,
    >,
    __y: reverse_iterator<
        __tree_const_iterator<
            SegmentedTable_Segment<T, N>,
            *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        >,
    >,
) -> bool {
    __Cr_op_ne_T_T_76893::<
        SegmentedTable_Segment<T, N>,
        __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
    >(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne_T_T_222_5f9c1<T: Copy>(
    __x: reverse_iterator<__wrap_iter<*mut T>>,
    __y: reverse_iterator<__wrap_iter<*mut T>>,
) -> bool {
    !__Cr_op_eq_T_T_bc68b::<T>(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne_T_T_222_92fb3<T: Copy>(
    __x: reverse_iterator<__wrap_iter<*const T>>,
    __y: reverse_iterator<__wrap_iter<*const T>>,
) -> bool {
    !__Cr_op_eq_T_T_1f82b::<T>(__x.base(), __y.base())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn op_ne_reverse_iterator___iterator_0_ref<T: Copy>(
    __x: reverse_iterator<transform_view___iterator<T>>,
    __y: reverse_iterator<transform_view___iterator<T>>,
) -> bool {
    !op_eq::<T>(__x.base(), __y.base())
}

#[inline]
pub unsafe fn __Cr_op_ne_T_T_222_56ceb<T: Copy>(
    __x: reverse_iterator<DerefPtrIterator<T>>,
    __y: reverse_iterator<DerefPtrIterator<T>>,
) -> bool {
    !__x.base().op_eq(__y.base())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn op_ne_reverse_iterator_WriteIterator_ref<T: Copy, const N: usize>(
    __x: reverse_iterator<SegmentedTable_WriteIterator<T, N>>,
    __y: reverse_iterator<SegmentedTable_WriteIterator<T, N>>,
) -> bool {
    __x.base().op_ne(__y.base())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_op_ne_T_T_222_ec6eb<T: Copy>(
    __x: reverse_iterator<Graph_OperationIterator<T>>,
    __y: reverse_iterator<Graph_OperationIterator<T>>,
) -> bool {
    __x.base().op_ne(__y.base())
}

#[inline]
pub unsafe fn make_reverse_iterator<_Iter: Copy>(__i: _Iter) -> reverse_iterator<_Iter> {
    reverse_iterator::<_Iter>::new(__i)
}
