// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/move_iterator.h

use crate::lib::__iterator::iter_move::iter_move;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__utility::pair::pair;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData, SnapshotTableTest_KeyData_Test_TestBody_Data,
};
#[cfg(feature = "v8")]
use crate::include::v8_inspector::V8StackTraceId;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    NoKeyData, SnapshotTable_SnapshotData, turboshaft_SnapshotTableEntry_13633,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_Nestability;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator<_Iter> {
    pub __current_: _Iter,
}

#[cfg(feature = "v8")]
pub type move_iterator_8d64 = move_iterator<*mut *mut pair<*const PendingAssessment, i32>>;

#[cfg(feature = "v8")]
pub type move_iterator_pair_i32_V8StackTraceId_ptr_ptr = move_iterator<*mut *mut pair<i32, V8StackTraceId>>;

pub type move_iterator_pair_usize_usize_ptr_ptr = move_iterator<*mut *mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type move_iterator_7035 =
    move_iterator<*mut *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>>;

#[cfg(feature = "unittests")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_736d4 = move_iterator<
    *mut *mut SnapshotTable_SnapshotData<bool, SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData>,
>;

#[cfg(feature = "v8")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_52377 =
    move_iterator<*mut *mut SnapshotTable_SnapshotData<bool, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_d4b26 =
    move_iterator<*mut *mut SnapshotTable_SnapshotData<*const ValueNode, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_360d7 =
    move_iterator<*mut *mut SnapshotTable_SnapshotData<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

#[cfg(feature = "unittests")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_80491 =
    move_iterator<*mut *mut SnapshotTable_SnapshotData<i32, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_22235 =
    move_iterator<*mut *mut SnapshotTable_SnapshotData<MapMaskAndOr, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_4d193 =
    move_iterator<*mut *mut SnapshotTable_SnapshotData<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_54be6 =
    move_iterator<*mut *mut SnapshotTable_SnapshotData<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_4a394 = move_iterator<
    *mut *mut SnapshotTable_SnapshotData<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_d4ed8 =
    move_iterator<*mut *mut SnapshotTable_SnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_f9d47 =
    move_iterator<*mut *mut SnapshotTable_SnapshotData<Type, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_b54bd =
    move_iterator<*mut *mut SnapshotTable_SnapshotData<*mut ValueNode, NoKeyData>>;

#[cfg(feature = "v8")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_ca4ff =
    move_iterator<*mut *mut SnapshotTable_SnapshotData<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type __Cr_move_iterator_SnapshotData_ptr_ptr_4d9b0 =
    move_iterator<*mut *mut SnapshotTable_SnapshotData<ValueType, NoKeyData>>;

#[cfg(feature = "unittests")]
pub type move_iterator_2a0b = move_iterator<
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        bool,
        SnapshotTableTest_ChangeTrackingSnapshotTable_Test_TestBody_KeyData,
    >,
>;

#[cfg(feature = "unittests")]
pub type move_iterator_bfe2 =
    move_iterator<*mut *mut turboshaft_SnapshotTableEntry_13633<i32, SnapshotTableTest_KeyData_Test_TestBody_Data>>;

#[cfg(feature = "v8")]
pub type move_iterator_048d = move_iterator<*mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type move_iterator_27bf = move_iterator<*mut *mut turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type move_iterator_232d = move_iterator<
    *mut *mut turboshaft_SnapshotTableEntry_13633<
        OpIndex,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::KeyData,
    >,
>;

#[cfg(feature = "v8")]
pub type move_iterator_c613 =
    move_iterator<*mut *mut turboshaft_SnapshotTableEntry_13633<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type move_iterator_f688 = move_iterator<*mut *mut turboshaft_SnapshotTableEntry_13633<*mut ValueNode, ObjectField>>;

impl<_Iter: Copy> move_iterator<_Iter> {
    #[inline]
    pub unsafe fn new(__i: _Iter) -> Self { Self { __current_: __i } }

    #[inline]
    pub unsafe fn base(this: *const Self) -> *const _Iter { &raw const (*this).__current_ }
}

impl<T: Copy> move_iterator<*mut T> {
    #[inline]
    pub unsafe fn __Cr_op_inc_4a153(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_const_990fd(this: *const Self) -> *mut T {
        iter_move.__iter_move_call_T_const_73_eb93f::<T>((*this).__current_)
    }
}

impl<T: Copy> move_iterator<__wrap_iter<*mut T>> {
    #[inline]
    pub unsafe fn __Cr_op_inc_ce03f(this: *mut Self) -> *mut Self {
        __wrap_iter::<*mut T>::__Cr_op_inc_0be8d(&raw mut (*this).__current_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_const_9ff97(this: *const Self) -> *mut T {
        iter_move.__iter_move_call_T_const_73_bc165::<T>((*this).__current_)
    }

    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self { Self::new(self.__current_.__Cr_op_add_isize_const_972f5(__n)) }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter::<*mut T>::__Cr_op_add_assign_isize_e160d(&raw mut (*this).__current_, __n);
        this
    }
}

#[inline]
pub unsafe fn op_eq<T: Copy>(
    __x: *const move_iterator<__wrap_iter<*mut T>>,
    __y: *const move_iterator<__wrap_iter<*mut T>>,
) -> bool {
    __Cr_op_eq_T_T_bc68b::<T>(
        *move_iterator::<__wrap_iter<*mut T>>::base(__x),
        *move_iterator::<__wrap_iter<*mut T>>::base(__y),
    )
}

#[inline]
pub unsafe fn __Cr_op_sub_T_T_306_1586b<T: Copy>(
    __x: *const move_iterator<*mut T>,
    __y: *const move_iterator<*mut T>,
) -> isize {
    rt::ptr_diff(*move_iterator::<*mut T>::base(__x), *move_iterator::<*mut T>::base(__y))
}

#[inline]
pub unsafe fn __Cr_op_sub_T_T_306_e1eab<T: Copy>(
    __x: *const move_iterator<__wrap_iter<*mut T>>,
    __y: *const move_iterator<__wrap_iter<*mut T>>,
) -> isize {
    __Cr_op_sub_T_T_218_cf9af::<T>(
        *move_iterator::<__wrap_iter<*mut T>>::base(__x),
        *move_iterator::<__wrap_iter<*mut T>>::base(__y),
    )
}

#[inline]
pub unsafe fn make_move_iterator<T: Copy>(__i: __wrap_iter<*mut T>) -> move_iterator<__wrap_iter<*mut T>> {
    move_iterator::<__wrap_iter<*mut T>>::new(__i)
}
