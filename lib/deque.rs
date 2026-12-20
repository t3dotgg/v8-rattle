// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::include::v8_platform::{IdleTask, Task};
use crate::lib::absl::memory::memory::Construct;
use crate::lib::compare::strong_ordering;
use crate::lib::iterator::{AddAssign, PushBack};
use crate::lib::memory::{
    ConstructAt, ConstructAtI32WithNa, __allocator_destructor, allocator, allocator_traits, default_delete, unique_ptr,
    unique_ptr_2,
};
use crate::lib::split_buffer::{SplitBufferAllocator, SplitBufferConstructTransaction, __split_buffer_pointer_layout};
use crate::lib::stack::{Back, NewMove};
use crate::lib::utility::{pair, swap_mut};
use crate::lib::vector::vector;
use crate::src::handles::handles::Handle;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::environment::ArgSpec;
#[cfg(feature = "torque_base")]
use crate::src::torque::cfg::Block;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData,
};
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::compile::Frag;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::prefilter::PrefilterInfo;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::walker::WalkState;
#[cfg(feature = "v8")]
use crate::include::v8_inspector::V8StackTraceId;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::lib::split_buffer::{SplitBufferPointerLayoutPtrRecyclingZoneAllocator, SplitBufferRecyclingZoneAllocator};
#[cfg(feature = "v8")]
use crate::lib::utility::PairDefaultForegroundTaskRunnerNestability;
#[cfg(feature = "v8")]
use crate::src::codegen::compiler::TurbofanCompilationJob;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableEntryNoKeyData, SnapshotTableSnapshotData,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::inspector::v8_console_message::V8ConsoleMessage;
#[cfg(feature = "v8")]
use crate::src::logging::metrics::DelayedEventBase;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::module::{InState2, ModuleStatus};
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::Tagged;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::TrustedObject;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapGraphEdgeType};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __deque_iterator<_ValueType, _Pointer, _MapPointer> {
    pub __m_iter: *const *mut _ValueType,
    pub __ptr: _Pointer,
    pub _of: std::marker::PhantomData<_MapPointer>,
}

#[cfg(feature = "unittests")]
pub type DequeIteratorBoolWalkState =
    __deque_iterator<WalkState<bool>, *mut WalkState<bool>, *mut *mut WalkState<bool>>;

#[cfg(feature = "unittests")]
pub type DequeIteratorI32WalkState = __deque_iterator<WalkState<i32>, *mut WalkState<i32>, *mut *mut WalkState<i32>>;

#[cfg(feature = "unittests")]
pub type DequeIteratorFrag = __deque_iterator<WalkState<Frag>, *mut WalkState<Frag>, *mut *mut WalkState<Frag>>;

#[cfg(feature = "unittests")]
pub type DequeIteratorPrefilterInfo = __deque_iterator<
    WalkState<*mut PrefilterInfo>,
    *mut WalkState<*mut PrefilterInfo>,
    *mut *mut WalkState<*mut PrefilterInfo>,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorRegexp =
    __deque_iterator<WalkState<*mut Regexp>, *mut WalkState<*mut Regexp>, *mut *mut WalkState<*mut Regexp>>;

#[cfg(feature = "v8")]
pub type DequeIteratorPendingAssessment = __deque_iterator<
    pair<*const PendingAssessment, i32>,
    *mut pair<*const PendingAssessment, i32>,
    *mut *mut pair<*const PendingAssessment, i32>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorI32 = __deque_iterator<
    pair<i32, V8StackTraceId>,
    *const pair<i32, V8StackTraceId>,
    *const *const pair<i32, V8StackTraceId>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorI32Pair =
    __deque_iterator<pair<i32, V8StackTraceId>, *mut pair<i32, V8StackTraceId>, *mut *mut pair<i32, V8StackTraceId>>;

pub type DequeIteratorUsize =
    __deque_iterator<pair<usize, usize>, *mut pair<usize, usize>, *mut *mut pair<usize, usize>>;

#[cfg(feature = "v8")]
pub type DequeIteratorString =
    __deque_iterator<pair<Tagged<String>, i32>, *mut pair<Tagged<String>, i32>, *mut *mut pair<Tagged<String>, i32>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
pub type DequeIteratorFn = __deque_iterator<
    pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    *mut *mut pair<Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
>;

pub type DequeIteratorIdleTask = __deque_iterator<
    unique_ptr<IdleTask, default_delete<IdleTask>>,
    *mut unique_ptr<IdleTask, default_delete<IdleTask>>,
    *mut *mut unique_ptr<IdleTask, default_delete<IdleTask>>,
>;

pub type DequeIteratorTask = __deque_iterator<
    unique_ptr<Task, default_delete<Task>>,
    *mut unique_ptr<Task, default_delete<Task>>,
    *mut *mut unique_ptr<Task, default_delete<Task>>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorTurbofanCompilationJob = __deque_iterator<
    unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
    *mut *mut unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorDelayedEventBase = __deque_iterator<
    unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>,
    *mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>,
    *mut *mut unique_ptr<DelayedEventBase, default_delete<DelayedEventBase>>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorV8ConsoleMessage = __deque_iterator<
    unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>,
    *mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>,
    *mut *mut unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>,
>;

#[cfg(feature = "redline")]
pub type DequeIteratorArgSpec = __deque_iterator<
    vector<ArgSpec, allocator<ArgSpec>>,
    *mut vector<ArgSpec, allocator<ArgSpec>>,
    *mut *mut vector<ArgSpec, allocator<ArgSpec>>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorDeserializationUnit = __deque_iterator<
    vector<DeserializationUnit, allocator<DeserializationUnit>>,
    *mut vector<DeserializationUnit, allocator<DeserializationUnit>>,
    *mut *mut vector<DeserializationUnit, allocator<DeserializationUnit>>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSourceTextModule = __deque_iterator<
    Handle<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
    *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
    *mut *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorTrustedObject =
    __deque_iterator<Handle<TrustedObject>, *mut Handle<TrustedObject>, *mut *mut Handle<TrustedObject>>;

#[cfg(feature = "unittests")]
pub type DequeIteratorSnapshotData = __deque_iterator<
    SnapshotTableSnapshotData<bool, TestBodyKeyData>,
    *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
    *mut *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_2 = __deque_iterator<
    SnapshotTableSnapshotData<bool>,
    *mut SnapshotTableSnapshotData<bool>,
    *mut *mut SnapshotTableSnapshotData<bool>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_3 = __deque_iterator<
    SnapshotTableSnapshotData<*const ValueNode>,
    *mut SnapshotTableSnapshotData<*const ValueNode>,
    *mut *mut SnapshotTableSnapshotData<*const ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorSnapshotData_4 = __deque_iterator<
    SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut *mut SnapshotTableSnapshotData<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorSnapshotData_5 = __deque_iterator<
    SnapshotTableSnapshotData<i32>,
    *mut SnapshotTableSnapshotData<i32>,
    *mut *mut SnapshotTableSnapshotData<i32>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_6 = __deque_iterator<
    SnapshotTableSnapshotData<MapMaskAndOr>,
    *mut SnapshotTableSnapshotData<MapMaskAndOr>,
    *mut *mut SnapshotTableSnapshotData<MapMaskAndOr>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_7 = __deque_iterator<
    SnapshotTableSnapshotData<OpIndex, KeyData>,
    *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_8 = __deque_iterator<
    SnapshotTableSnapshotData<OpIndex, VariableData>,
    *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_9 = __deque_iterator<
    SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_10 = __deque_iterator<
    SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_11 = __deque_iterator<
    SnapshotTableSnapshotData<Type>,
    *mut SnapshotTableSnapshotData<Type>,
    *mut *mut SnapshotTableSnapshotData<Type>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_12 = __deque_iterator<
    SnapshotTableSnapshotData<*mut ValueNode>,
    *mut SnapshotTableSnapshotData<*mut ValueNode>,
    *mut *mut SnapshotTableSnapshotData<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_13 = __deque_iterator<
    SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
    *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorSnapshotData_14 = __deque_iterator<
    SnapshotTableSnapshotData<ValueType>,
    *mut SnapshotTableSnapshotData<ValueType>,
    *mut *mut SnapshotTableSnapshotData<ValueType>,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorBoolSnapshotTableEntryKeyData = __deque_iterator<
    SnapshotTableEntry<bool, TestBodyKeyData>,
    *mut SnapshotTableEntry<bool, TestBodyKeyData>,
    *mut *mut SnapshotTableEntry<bool, TestBodyKeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorBoolSnapshotTableEntryNoKeyData = __deque_iterator<
    SnapshotTableEntryNoKeyData<bool>,
    *mut SnapshotTableEntryNoKeyData<bool>,
    *mut *mut SnapshotTableEntryNoKeyData<bool>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorValueNodeNoKeyData = __deque_iterator<
    SnapshotTableEntryNoKeyData<*const ValueNode>,
    *mut SnapshotTableEntryNoKeyData<*const ValueNode>,
    *mut *mut SnapshotTableEntryNoKeyData<*const ValueNode>,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorI32SnapshotTableEntryTestBodyData = __deque_iterator<
    SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
    *mut *mut SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

#[cfg(feature = "unittests")]
pub type DequeIteratorI32SnapshotTableEntryNoKeyData = __deque_iterator<
    SnapshotTableEntryNoKeyData<i32>,
    *mut SnapshotTableEntryNoKeyData<i32>,
    *mut *mut SnapshotTableEntryNoKeyData<i32>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorMapMaskAndOr = __deque_iterator<
    SnapshotTableEntryNoKeyData<MapMaskAndOr>,
    *mut SnapshotTableEntryNoKeyData<MapMaskAndOr>,
    *mut *mut SnapshotTableEntryNoKeyData<MapMaskAndOr>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorOpIndexKeyData = __deque_iterator<
    SnapshotTableEntry<OpIndex, KeyData>,
    *mut SnapshotTableEntry<OpIndex, KeyData>,
    *mut *mut SnapshotTableEntry<OpIndex, KeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorOpIndexVariableData = __deque_iterator<
    SnapshotTableEntry<OpIndex, VariableData>,
    *mut SnapshotTableEntry<OpIndex, VariableData>,
    *mut *mut SnapshotTableEntry<OpIndex, VariableData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorOpIndexKeyData_2 = __deque_iterator<
    SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *mut *mut SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorStoreObservability = __deque_iterator<
    SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
    *mut *mut SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorType = __deque_iterator<
    SnapshotTableEntryNoKeyData<Type>,
    *mut SnapshotTableEntryNoKeyData<Type>,
    *mut *mut SnapshotTableEntryNoKeyData<Type>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorValueNodeNoKeyData_2 = __deque_iterator<
    SnapshotTableEntryNoKeyData<*mut ValueNode>,
    *mut SnapshotTableEntryNoKeyData<*mut ValueNode>,
    *mut *mut SnapshotTableEntryNoKeyData<*mut ValueNode>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorValueNodeObjectField = __deque_iterator<
    SnapshotTableEntry<*mut ValueNode, ObjectField>,
    *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
    *mut *mut SnapshotTableEntry<*mut ValueNode, ObjectField>,
>;

#[cfg(feature = "v8")]
pub type DequeIteratorValueType = __deque_iterator<
    SnapshotTableEntryNoKeyData<ValueType>,
    *mut SnapshotTableEntryNoKeyData<ValueType>,
    *mut *mut SnapshotTableEntryNoKeyData<ValueType>,
>;

impl<_ValueType: Copy> __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType> {
    #[inline]
    pub unsafe fn new(__it: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>) -> Self {
        Self { __m_iter: __it.__m_iter, __ptr: __it.__ptr, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn inc<const N: isize>(this: *mut Self) -> *mut Self {
        (*this).__ptr = (*this).__ptr.add(1);
        if rt::ptr_diff((*this).__ptr, *(*this).__m_iter) == N {
            (*this).__m_iter = (*this).__m_iter.add(1);
            (*this).__ptr = *(*this).__m_iter;
        }
        this
    }
}

impl<_ValueType: Copy, _Pointer: Copy, _MapPointer: Copy> __deque_iterator<_ValueType, _Pointer, _MapPointer> {
    #[inline]
    pub unsafe fn deref(self) -> _Pointer { self.__ptr }

    #[inline]
    pub unsafe fn arrow(self) -> _Pointer { self.__ptr }

    #[inline]
    pub unsafe fn with_m(__m: *const *mut _ValueType, __p: _Pointer) -> Self {
        Self { __m_iter: __m, __ptr: __p, _of: std::marker::PhantomData }
    }
}

impl<_ValueType: Copy> __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType> {
    #[inline]
    pub unsafe fn inc<const N: isize>(this: *mut Self) -> *mut Self {
        (*this).__ptr = (*this).__ptr.add(1);
        if rt::ptr_diff((*this).__ptr, *(*this).__m_iter) == N {
            (*this).__m_iter = (*this).__m_iter.add(1);
            (*this).__ptr = *(*this).__m_iter;
        }
        this
    }

    #[inline]
    pub unsafe fn dec<const N: usize>(this: *mut Self) -> *mut Self {
        if (*this).__ptr == *(*this).__m_iter {
            (*this).__m_iter = (*this).__m_iter.sub(1);
            (*this).__ptr = (*(*this).__m_iter).add(N);
        }
        (*this).__ptr = (*this).__ptr.sub(1);
        this
    }

    #[inline]
    pub unsafe fn add_assign<const N: isize>(this: *mut Self, mut __n: isize) -> *mut Self {
        if __n != 0 {
            __n = __n.wrapping_add(rt::ptr_diff((*this).__ptr, *(*this).__m_iter));
            // (__n < 0)
            if __n > 0 {
                (*this).__m_iter = (*this).__m_iter.offset(__n / N);
                (*this).__ptr = (*(*this).__m_iter).offset(__n % N);
            } else {
                let z: isize = (N - 1).wrapping_sub(__n);
                (*this).__m_iter = (*this).__m_iter.offset((z / N).wrapping_neg());
                (*this).__ptr = (*(*this).__m_iter).offset(N - 1 - z % N);
            }
        }
        this
    }

    #[inline]
    pub unsafe fn add<const N: isize>(self, __n: isize) -> Self {
        let mut t = self;
        Self::add_assign::<N>(&raw mut t, __n);
        t
    }
}

#[cfg(feature = "v8")]
impl<_Pointer: Copy, _MapPointer: Copy>
    __deque_iterator<PairDefaultForegroundTaskRunnerNestability, _Pointer, _MapPointer>
{
    #[inline]
    pub unsafe fn post_inc(this: *mut Self, p1: i32) -> Self
    where
        Self: Inc<32>,
    {
        let tmp = *this;
        <Self as Inc<32>>::inc(this);
        tmp
    }
}

impl<T: Copy> __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T> {
    #[inline]
    pub unsafe fn sub_assign(this: *mut Self, __n: isize) -> *mut Self {
        Self::add_assign::<64>(this, __n.wrapping_neg())
    }

    #[inline]
    pub unsafe fn sub(self, __n: isize) -> Self {
        let mut t = self;
        Self::sub_assign(&raw mut t, __n);
        t
    }

    #[inline]
    pub unsafe fn index(self, __n: isize) -> *mut *mut T { self.add::<64>(__n).deref() }
}

#[inline]
pub unsafe fn sub<_ValueType: Copy, const N: isize>(
    __x: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>,
    __y: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>,
) -> isize {
    if !eq::<_ValueType>(__x, __y) {
        return rt::ptr_diff(__x.__m_iter, __y.__m_iter)
            .wrapping_mul(N)
            .wrapping_add(rt::ptr_diff(__x.__ptr, *__x.__m_iter))
            .wrapping_sub(rt::ptr_diff(__y.__ptr, *__y.__m_iter));
    }
    0
}

#[inline]
pub unsafe fn sub_2<_ValueType: Copy, const N: isize>(
    __x: __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>,
    __y: __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>,
) -> isize {
    if !eq_2::<_ValueType>(__x, __y) {
        return rt::ptr_diff(__x.__m_iter, __y.__m_iter)
            .wrapping_mul(N)
            .wrapping_add(rt::ptr_diff(__x.__ptr, *__x.__m_iter))
            .wrapping_sub(rt::ptr_diff(__y.__ptr, *__y.__m_iter));
    }
    0
}

#[inline]
pub unsafe fn eq<_ValueType: Copy>(
    __x: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>,
    __y: __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>,
) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn eq_2<_ValueType: Copy>(
    __x: __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>,
    __y: __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>,
) -> bool {
    __x.__ptr == __y.__ptr
}

#[inline]
pub unsafe fn cmp<T: Copy>(
    __x: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __y: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
) -> strong_ordering {
    if __x.__m_iter < __y.__m_iter {
        return strong_ordering::LESS;
    }
    if __x.__m_iter == __y.__m_iter {
        return if __x.__ptr < __y.__ptr {
            strong_ordering::LESS
        } else if __x.__ptr > __y.__ptr {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        };
    }
    strong_ordering::GREATER
}

impl<_ValueType: Copy, const N: isize> Inc<N> for __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self {
        __deque_iterator::<_ValueType, *mut _ValueType, *mut *mut _ValueType>::inc::<N>(this)
    }
}

impl<_ValueType: Copy, const N: isize> Inc<N>
    for __deque_iterator<_ValueType, *const _ValueType, *const *const _ValueType>
{
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self {
        __deque_iterator::<_ValueType, *const _ValueType, *const *const _ValueType>::inc::<N>(this)
    }
}

pub trait Inc<const N: isize>: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

impl<_ValueType: Copy, const N: isize> AddAssign<N>
    for __deque_iterator<_ValueType, *mut _ValueType, *mut *mut _ValueType>
{
    #[inline(always)]
    unsafe fn add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __deque_iterator::<_ValueType, *mut _ValueType, *mut *mut _ValueType>::add_assign::<N>(this, __n)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __segmented_iterator_traits<_Iterator> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<_Iterator>,
}

impl<T: Copy> __segmented_iterator_traits<__deque_iterator<T, *mut T, *mut *mut T>> {
    #[inline]
    pub unsafe fn __segment(__iter: __deque_iterator<T, *mut T, *mut *mut T>) -> *const *mut T { __iter.__m_iter }

    #[inline]
    pub unsafe fn __local(__iter: __deque_iterator<T, *mut T, *mut *mut T>) -> *mut T { __iter.__ptr }

    #[inline]
    pub unsafe fn __begin(__iter: *const *mut T) -> *mut T { *__iter }

    #[inline]
    pub unsafe fn __end<const N: usize>(__iter: *const *mut T) -> *mut T { (*__iter).add(N) }

    #[inline]
    pub unsafe fn __compose<const N: usize>(
        mut __segment: *const *mut T,
        __local: *mut T,
    ) -> __deque_iterator<T, *mut T, *mut *mut T> {
        if !__segment.is_null() && __local == Self::__end::<N>(__segment) {
            __segment = __segment.add(1);
            return __deque_iterator::with_m(__segment, *__segment);
        }
        __deque_iterator::with_m(__segment, __local)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct deque<_Tp> {
    pub __map: SplitBufferAllocator<*mut _Tp>,
    pub __start: usize,
    pub __size: usize,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DequeRecyclingZoneAllocator<_Tp> {
    pub __map: SplitBufferRecyclingZoneAllocator<*mut _Tp>,
    pub __start: usize,
    pub __size: usize,
    pub __alloc: RecyclingZoneAllocator<_Tp>,
}

#[cfg(feature = "v8")]
pub type DequeSourceTextModule = DequeRecyclingZoneAllocator<
    Handle<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
>;

impl<_Tp: Copy> deque<_Tp> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self { Self { __map: SplitBufferAllocator::<*mut _Tp>::new(), __start: 0, __size: 0 } }

    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        Self::clear_2::<N, M>(this);
        let mut i = __split_buffer_pointer_layout::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base);
        let e = __split_buffer_pointer_layout::<*mut _Tp>::end(&raw mut (*this).__map.base);
        while i != e {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(Self::__alloc(this), *i, N);
            i = i.add(1);
        }
        SplitBufferAllocator::<*mut _Tp>::destroy(&raw mut (*this).__map);
    }

    #[inline]
    pub unsafe fn destroy_2<const N: usize, const M: isize>(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::clear::<N, M>(this);
        let mut i = __split_buffer_pointer_layout::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base);
        let e = __split_buffer_pointer_layout::<*mut _Tp>::end(&raw mut (*this).__map.base);
        while i != e {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(Self::__alloc(this), *i, N);
            i = i.add(1);
        }
        SplitBufferAllocator::<*mut _Tp>::destroy(&raw mut (*this).__map);
    }

    #[inline]
    pub unsafe fn destroy_3<const N: usize>(this: *mut Self)
    where
        Self: Clear,
    {
        <Self as Clear>::clear(this);
        let mut i: *mut *mut _Tp = __split_buffer_pointer_layout::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base);
        let e: *mut *mut _Tp = __split_buffer_pointer_layout::<*mut _Tp>::end(&raw mut (*this).__map.base);
        while i != e {
            allocator_traits::<allocator<_Tp>>::deallocate_allocator(Self::__alloc(this), *i, N);
            i = i.add(1);
        }
        SplitBufferAllocator::<*mut _Tp>::destroy_2(&raw mut (*this).__map);
    }

    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut allocator<_Tp> { &raw mut (*this).__map as *mut allocator<_Tp> }

    // iterators:

    #[inline]
    pub unsafe fn begin_mut<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let mp =
            __split_buffer_pointer_layout::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base).add((*this).__start / N);
        __deque_iterator::with_m(
            mp,
            if __split_buffer_pointer_layout::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add((*this).__start % N)
            },
        )
    }

    #[inline]
    pub unsafe fn begin<const N: usize>(this: *const Self) -> __deque_iterator<_Tp, *const _Tp, *const *const _Tp> {
        let mp =
            __split_buffer_pointer_layout::<*mut _Tp>::begin(&raw const (*this).__map.base).add((*this).__start / N);
        __deque_iterator::with_m(
            mp,
            if __split_buffer_pointer_layout::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add((*this).__start % N)
            },
        )
    }

    #[inline]
    pub unsafe fn end_mut<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let p = Self::size(this).wrapping_add((*this).__start);
        let mp = __split_buffer_pointer_layout::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base).add(p / N);
        __deque_iterator::with_m(
            mp,
            if __split_buffer_pointer_layout::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add(p % N)
            },
        )
    }

    #[inline]
    pub unsafe fn end_mut_2<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let p: usize = Self::size(this).wrapping_add((*this).__start);
        let mp: *mut *mut _Tp =
            __split_buffer_pointer_layout::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base).add(p / N);
        __deque_iterator::with_m(
            mp,
            if __split_buffer_pointer_layout::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add(p % N)
            },
        )
    }

    #[inline]
    pub unsafe fn end<const N: usize>(this: *const Self) -> __deque_iterator<_Tp, *const _Tp, *const *const _Tp> {
        let p = Self::size(this).wrapping_add((*this).__start);
        let mp = __split_buffer_pointer_layout::<*mut _Tp>::begin(&raw const (*this).__map.base).add(p / N);
        __deque_iterator::with_m(
            mp,
            if __split_buffer_pointer_layout::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add(p % N)
            },
        )
    }

    /// capacity:
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size(this) }

    #[inline]
    pub unsafe fn __size_mut(this: *mut Self) -> *mut usize { &raw mut (*this).__size }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> *const usize { &raw const (*this).__size }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn __capacity<const N: usize>(this: *const Self) -> usize {
        if __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base) == 0 {
            0
        } else {
            __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base)
                .wrapping_mul(N)
                .wrapping_sub(1)
        }
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start }

    #[inline]
    pub unsafe fn __front_spare_blocks<const N: usize>(this: *const Self) -> usize { Self::__front_spare(this) / N }

    #[inline]
    pub unsafe fn __back_spare<const N: usize>(this: *const Self) -> usize {
        Self::__capacity::<N>(this).wrapping_sub((*this).__start.wrapping_add(Self::size(this)))
    }

    #[inline]
    pub unsafe fn __back_spare_blocks<const N: usize>(this: *const Self) -> usize { Self::__back_spare::<N>(this) / N }

    #[inline]
    pub unsafe fn __maybe_remove_front_spare<const N: usize>(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks::<N>(this) >= 2 || (!__keep_one && Self::__front_spare_blocks::<N>(this) != 0) {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(
                Self::__alloc(this),
                *SplitBufferAllocator::<*mut _Tp>::front(&raw mut (*this).__map),
                N,
            );
            SplitBufferAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
            (*this).__start = (*this).__start.wrapping_sub(N);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn __maybe_remove_back_spare<const N: usize>(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks::<N>(this) >= 2 || (!__keep_one && Self::__back_spare_blocks::<N>(this) != 0) {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(
                Self::__alloc(this),
                *__split_buffer_pointer_layout::<*mut _Tp>::back(&raw mut (*this).__map.base),
                N,
            );
            SplitBufferAllocator::<*mut _Tp>::pop_back(&raw mut (*this).__map);
            return true;
        }
        false
    }

    /// element access:
    #[inline]
    pub unsafe fn index_mut<const N: usize>(this: *mut Self, __i: usize) -> *mut _Tp {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p = (*this).__start.wrapping_add(__i);
        (*__split_buffer_pointer_layout::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base).add(p / N)).add(p % N)
    }

    #[inline]
    pub unsafe fn index<const N: usize>(this: *const Self, __i: usize) -> *const _Tp {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1547: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p = (*this).__start.wrapping_add(__i);
        (*__split_buffer_pointer_layout::<*mut _Tp>::begin(&raw const (*this).__map.base).add(p / N)).add(p % N)
    }

    #[inline]
    pub unsafe fn front<const N: usize>(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*__split_buffer_pointer_layout::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base).add((*this).__start / N))
            .add((*this).__start % N)
    }

    #[inline]
    pub unsafe fn back_mut<const N: usize>(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p = Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        (*__split_buffer_pointer_layout::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base).add(p / N)).add(p % N)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn push_back_copy<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
            *a,
            Self::end_mut::<N>(this).deref(),
            *__v,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn push_back_move<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_ref_3::<allocator<_Tp>, _Tp>(
            *a,
            Self::end_mut::<N>(this).deref(),
            *__v,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn push_back<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        _Tp: NewWithZone<*mut _Tp, (), false, (), (), false>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct::<_Tp, *mut _Tp, (), false, (), (), false>(
            *a,
            Self::end_mut::<N>(this).deref(),
            __v,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn push_back_move_2<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<_Tp>>::construct_ref_4::<allocator<_Tp>, _Tp>(
            *a,
            Self::end_mut::<N>(this).deref(),
            __v,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn emplace_back<const N: usize>(this: *mut Self) -> *mut _Tp
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
        allocator_traits<allocator<_Tp>>: Construct<allocator<_Tp>, _Tp>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        <allocator_traits<allocator<_Tp>> as Construct<allocator<_Tp>, _Tp>>::construct(
            *a,
            Self::end_mut::<N>(this).deref(),
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::dec::<N>(&mut Self::end_mut::<N>(this))).deref()
    }

    /// Create back capacity for one block of elements.
    /// Strong guarantee.  Either do it or don't touch anything.
    #[cfg(feature = "v8")]
    pub unsafe fn __add_back_capacity<const N: usize>(this: *mut Self)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__front_spare(this) >= N {
            (*this).__start = (*this).__start.wrapping_sub(N);
            let mut pt = *SplitBufferAllocator::<*mut _Tp>::front(&raw mut (*this).__map);
            SplitBufferAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
            SplitBufferAllocator::<*mut _Tp>::emplace_back(&raw mut (*this).__map, &raw mut pt);
        } else if __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base)
            < __split_buffer_pointer_layout::<*mut _Tp>::capacity(&raw const (*this).__map.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout::<*mut _Tp>::__back_spare(&raw const (*this).__map.base) != 0 {
                SplitBufferAllocator::<*mut _Tp>::emplace_back(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<_Tp>>::allocate::<_Tp>(a, N),
                );
            } else {
                SplitBufferAllocator::<*mut _Tp>::emplace_front(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<_Tp>>::allocate::<_Tp>(a, N),
                );
                // Done allocating, reorder capacity
                let mut pt = *SplitBufferAllocator::<*mut _Tp>::front(&raw mut (*this).__map);
                SplitBufferAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
                SplitBufferAllocator::<*mut _Tp>::emplace_back(&raw mut (*this).__map, &raw mut pt);
            }
        } else {
            rt::scoped!(
                SplitBufferAllocator<*mut _Tp>,
                buf = SplitBufferAllocator::<*mut _Tp>::with_cap(
                    2usize
                        .wrapping_mul(__split_buffer_pointer_layout::<*mut _Tp>::capacity(
                            &raw const (*this).__map.base
                        ))
                        .max(1),
                    __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base),
                    *__split_buffer_pointer_layout::<*mut _Tp>::__get_allocator(&raw mut (*this).__map.base)
                )
            );
            rt::scoped!(
                unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>,
                hold = unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::with_p_move(
                    allocator_traits::<allocator<_Tp>>::allocate::<_Tp>(a, N),
                    __allocator_destructor::<allocator<_Tp>>::new(a, N)
                )
            );
            SplitBufferAllocator::<*mut _Tp>::emplace_back(
                &raw mut buf,
                &mut unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::get(&raw const hold),
            );
            unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::release(&raw mut hold);
            let mut i = __split_buffer_pointer_layout::<*mut _Tp>::end(&raw mut (*this).__map.base);
            while i != __split_buffer_pointer_layout::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base) {
                i = i.sub(1);
                SplitBufferAllocator::<*mut _Tp>::emplace_front(&raw mut buf, i);
            }
            SplitBufferAllocator::<*mut _Tp>::__swap_without_allocator(&raw mut (*this).__map, &raw mut buf);
        }
    }

    pub unsafe fn __add_back_capacity_2<const N: usize>(this: *mut Self)
    where
        SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
        SplitBufferAllocator<*mut _Tp>: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a: *mut allocator<_Tp> = Self::__alloc(this);
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__front_spare(this) >= N {
            (*this).__start = (*this).__start.wrapping_sub(N);
            let mut pt = *SplitBufferAllocator::<*mut _Tp>::front(&raw mut (*this).__map);
            SplitBufferAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
            SplitBufferAllocator::<*mut _Tp>::emplace_back_2(&raw mut (*this).__map, &raw mut pt);
        } else if __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base)
            < __split_buffer_pointer_layout::<*mut _Tp>::capacity(&raw const (*this).__map.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if __split_buffer_pointer_layout::<*mut _Tp>::__back_spare(&raw const (*this).__map.base) != 0 {
                SplitBufferAllocator::<*mut _Tp>::emplace_back_2(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<_Tp>>::allocate_allocator(a, N),
                );
            } else {
                SplitBufferAllocator::<*mut _Tp>::emplace_front_2(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<allocator<_Tp>>::allocate_allocator(a, N),
                );
                // Done allocating, reorder capacity
                let mut pt = *SplitBufferAllocator::<*mut _Tp>::front(&raw mut (*this).__map);
                SplitBufferAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
                SplitBufferAllocator::<*mut _Tp>::emplace_back_2(&raw mut (*this).__map, &raw mut pt);
            }
        } else {
            rt::scoped!(
                SplitBufferAllocator<*mut _Tp>,
                buf = SplitBufferAllocator::<*mut _Tp>::with_cap_2(
                    2usize
                        .wrapping_mul(__split_buffer_pointer_layout::<*mut _Tp>::capacity(
                            &raw const (*this).__map.base
                        ))
                        .max(1),
                    __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base),
                    *__split_buffer_pointer_layout::<*mut _Tp>::__get_allocator(&raw mut (*this).__map.base)
                )
            );
            rt::scoped!(
                unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>,
                hold = unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::with_p_move(
                    allocator_traits::<allocator<_Tp>>::allocate_allocator(a, N),
                    __allocator_destructor::<allocator<_Tp>>::new(a, N)
                )
            );
            SplitBufferAllocator::<*mut _Tp>::emplace_back_2(
                &raw mut buf,
                &mut unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::get(&raw const hold),
            );
            unique_ptr_2::<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>::release(&raw mut hold);
            let mut i: *mut *mut _Tp = __split_buffer_pointer_layout::<*mut _Tp>::end(&raw mut (*this).__map.base);
            while i != __split_buffer_pointer_layout::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base) {
                i = i.sub(1);
                SplitBufferAllocator::<*mut _Tp>::emplace_front_2(&raw mut buf, i);
            }
            SplitBufferAllocator::<*mut _Tp>::__swap_without_allocator(&raw mut (*this).__map, &raw mut buf);
        }
    }

    pub unsafe fn pop_front<const N: usize>(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<N>(this, true);
    }

    pub unsafe fn pop_front_2<const N: usize>(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits::<allocator<_Tp>>::destroy::<_Tp, (), (), 0>(
            *a,
            (*__split_buffer_pointer_layout::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base)
                .add((*this).__start / N))
            .add((*this).__start % N),
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<N>(this, true);
    }

    pub unsafe fn pop_back<const N: usize>(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_sub(1);
        Self::__maybe_remove_back_spare::<N>(this, true);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __c: *mut Self) {
        SplitBufferAllocator::<*mut _Tp>::swap(&raw mut (*this).__map, &raw mut (*__c).__map);
        swap_mut::<usize>(&raw mut (*this).__start, &raw mut (*__c).__start);
        swap_mut::<usize>(Self::__size_mut(this), Self::__size_mut(__c));
    }

    #[inline]
    pub unsafe fn clear_2<const N: usize, const M: isize>(this: *mut Self) {
        let a = Self::__alloc(this);
        *Self::__size_mut(this) = 0;
        while __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base) > 2 {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(
                a,
                *SplitBufferAllocator::<*mut _Tp>::front(&raw mut (*this).__map),
                N,
            );
            SplitBufferAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
        }
        match __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base) {
            1 => {
                (*this).__start = (M / 2) as usize;
            }
            2 => {
                (*this).__start = N;
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn clear<const N: usize, const M: isize>(this: *mut Self)
    where
        _Tp: Destroy<(), (), (), 0, 0, 0>,
    {
        let a = Self::__alloc(this);
        let mut i = Self::begin_mut::<N>(this);
        let e = Self::end_mut::<N>(this);
        while !eq::<_Tp>(i, e) {
            allocator_traits::<allocator<_Tp>>::destroy::<_Tp, (), (), 0>(*a, i.deref());
            __deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::inc::<M>(&raw mut i);
        }
        *Self::__size_mut(this) = 0;
        while __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base) > 2 {
            allocator_traits::<allocator<_Tp>>::deallocate::<_Tp>(
                a,
                *SplitBufferAllocator::<*mut _Tp>::front(&raw mut (*this).__map),
                N,
            );
            SplitBufferAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
        }
        match __split_buffer_pointer_layout::<*mut _Tp>::size(&raw const (*this).__map.base) {
            1 => {
                (*this).__start = (M / 2) as usize;
            }
            2 => {
                (*this).__start = N;
            }
            _ => {}
        }
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> DequeRecyclingZoneAllocator<_Tp> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        Self::clear::<N, M>(this);
        let mut i =
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base);
        let e = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::end(&raw mut (*this).__map.base);
        while i != e {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::deallocate::<_Tp>(Self::__alloc(this), *i, N);
            i = i.add(1);
        }
        SplitBufferRecyclingZoneAllocator::<*mut _Tp>::destroy(&raw mut (*this).__map);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, __a: RecyclingZoneAllocator<_Tp>) {
        (*this).__map = SplitBufferRecyclingZoneAllocator::<*mut _Tp>::new(
            RecyclingZoneAllocator::<*mut _Tp>::from_recycling_zone_allocator::<_Tp>(__a),
        );
        (*this).__start = 0;
        (*this).__size = 0;
        (*this).__alloc = __a;
    }

    #[inline]
    pub unsafe fn __alloc(this: *mut Self) -> *mut RecyclingZoneAllocator<_Tp> { &raw mut (*this).__alloc }

    #[inline]
    pub unsafe fn begin_mut<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let mp = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base)
            .add((*this).__start / N);
        __deque_iterator::with_m(
            mp,
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add((*this).__start % N)
            },
        )
    }

    #[inline]
    pub unsafe fn end_mut<const N: usize>(this: *mut Self) -> __deque_iterator<_Tp, *mut _Tp, *mut *mut _Tp> {
        let p = Self::size(this).wrapping_add((*this).__start);
        let mp = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base)
            .add(p / N);
        __deque_iterator::with_m(
            mp,
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::empty(&raw const (*this).__map.base) {
                std::ptr::null_mut::<_Tp>()
            } else {
                (*mp).add(p % N)
            },
        )
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { *Self::__size(this) }

    #[inline]
    pub unsafe fn __size_mut(this: *mut Self) -> *mut usize { &raw mut (*this).__size }

    #[inline]
    pub unsafe fn __size(this: *const Self) -> *const usize { &raw const (*this).__size }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn __capacity<const N: usize>(this: *const Self) -> usize {
        if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::size(&raw const (*this).__map.base) == 0 {
            0
        } else {
            SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::size(&raw const (*this).__map.base)
                .wrapping_mul(N)
                .wrapping_sub(1)
        }
    }

    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize { (*this).__start }

    #[inline]
    pub unsafe fn __front_spare_blocks<const N: usize>(this: *const Self) -> usize { Self::__front_spare(this) / N }

    #[inline]
    pub unsafe fn __back_spare<const N: usize>(this: *const Self) -> usize {
        Self::__capacity::<N>(this).wrapping_sub((*this).__start.wrapping_add(Self::size(this)))
    }

    #[inline]
    pub unsafe fn __back_spare_blocks<const N: usize>(this: *const Self) -> usize { Self::__back_spare::<N>(this) / N }

    #[inline]
    pub unsafe fn __maybe_remove_front_spare<const N: usize>(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__front_spare_blocks::<N>(this) >= 2 || (!__keep_one && Self::__front_spare_blocks::<N>(this) != 0) {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::deallocate::<_Tp>(
                Self::__alloc(this),
                *SplitBufferRecyclingZoneAllocator::<*mut _Tp>::front(&raw mut (*this).__map),
                N,
            );
            SplitBufferRecyclingZoneAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
            (*this).__start = (*this).__start.wrapping_sub(N);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn __maybe_remove_back_spare<const N: usize>(this: *mut Self, __keep_one: bool) -> bool {
        if Self::__back_spare_blocks::<N>(this) >= 2 || (!__keep_one && Self::__back_spare_blocks::<N>(this) != 0) {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::deallocate::<_Tp>(
                Self::__alloc(this),
                *SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::back(&raw mut (*this).__map.base),
                N,
            );
            SplitBufferRecyclingZoneAllocator::<*mut _Tp>::pop_back(&raw mut (*this).__map);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __c: *mut Self) {
        (*this).__map = SplitBufferRecyclingZoneAllocator::<*mut _Tp>::new_move(&raw mut (*__c).__map);
        (*this).__start = (*__c).__start;
        (*this).__size = (*__c).__size;
        (*this).__alloc = (*__c).__alloc;
        (*__c).__start = 0;
        *Self::__size_mut(__c) = 0;
    }

    #[inline]
    pub unsafe fn index_mut<const N: usize>(this: *mut Self, __i: usize) -> *mut _Tp {
        rt::check!(
            __i < Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1539: libc++ Hardening assertion __i < size() failed: deque::operator[] index out of bounds\n"
                    .as_ptr()
            )
        );
        let p = (*this).__start.wrapping_add(__i);
        (*SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base)
            .add(p / N))
        .add(p % N)
    }

    #[inline]
    pub unsafe fn front<const N: usize>(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1570: libc++ Hardening assertion !empty() failed: deque::front called on an empty deque\n"
                    .as_ptr()
            )
        );
        (*SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base)
            .add((*this).__start / N))
        .add((*this).__start % N)
    }

    #[inline]
    pub unsafe fn back<const N: usize>(this: *mut Self) -> *mut _Tp {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:1582: libc++ Hardening assertion !empty() failed: deque::back called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p = Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        (*SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base)
            .add(p / N))
        .add(p % N)
    }

    pub unsafe fn push_back_copy<const N: usize>(this: *mut Self, __v: *const _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_ref_3::<*mut RecyclingZoneAllocator<_Tp>, _Tp>(
            a,
            Self::end_mut::<N>(this).deref(),
            *__v,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn push_back<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_ref_3::<*mut RecyclingZoneAllocator<_Tp>, _Tp>(
            a,
            Self::end_mut::<N>(this).deref(),
            *__v,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn push_back_2<const N: usize>(this: *mut Self, __v: *mut _Tp)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_ref_4::<*mut RecyclingZoneAllocator<_Tp>, _Tp>(
            a,
            Self::end_mut::<N>(this).deref(),
            __v,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn emplace_back_snapshot_table_entry<const N: usize>(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_ref_3::<*mut RecyclingZoneAllocator<_Tp>, _Tp>(
            a,
            Self::end_mut::<N>(this).deref(),
            *__args,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::dec::<N>(&mut Self::end_mut::<N>(this))).deref()
    }

    pub unsafe fn emplace_back_snapshot_table_entry_2<const N: usize>(this: *mut Self, __args: *mut _Tp) -> *mut _Tp
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<N>(this) == 0 {
            Self::__add_back_capacity::<N>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<_Tp>>::construct_ref_4::<*mut RecyclingZoneAllocator<_Tp>, _Tp>(
            a,
            Self::end_mut::<N>(this).deref(),
            __args,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<_Tp, *mut _Tp, *mut *mut _Tp>::dec::<N>(&mut Self::end_mut::<N>(this))).deref()
    }

    pub unsafe fn __add_back_capacity<const N: usize>(this: *mut Self)
    where
        SplitBufferConstructTransaction<
            *mut _Tp,
            RecyclingZoneAllocator<*mut _Tp>,
            SplitBufferRecyclingZoneAllocator<*mut _Tp>,
        >: rt::Destroy,
        unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>: rt::Destroy,
    {
        let a = Self::__alloc(this);
        // Else if __nb <= __map_.capacity() - __map_.size() then we need to allocate __nb buffers
        // Else need to allocate 1 buffer, *and* we need to reallocate __map_.
        if Self::__front_spare(this) >= N {
            (*this).__start = (*this).__start.wrapping_sub(N);
            let mut pt = *SplitBufferRecyclingZoneAllocator::<*mut _Tp>::front(&raw mut (*this).__map);
            SplitBufferRecyclingZoneAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
            SplitBufferRecyclingZoneAllocator::<*mut _Tp>::emplace_back(&raw mut (*this).__map, &raw mut pt);
        } else if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::size(&raw const (*this).__map.base)
            < SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::capacity(&raw const (*this).__map.base)
        {
            // we can put the new buffer into the map, but don't shift things around
            // until it is allocated.  If we throw, we don't need to fix
            // anything up (any added buffers are undetectible)
            if SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::__back_spare(
                &raw const (*this).__map.base,
            ) != 0
            {
                SplitBufferRecyclingZoneAllocator::<*mut _Tp>::emplace_back(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<RecyclingZoneAllocator<_Tp>>::allocate::<_Tp>(a, N),
                );
            } else {
                SplitBufferRecyclingZoneAllocator::<*mut _Tp>::emplace_front(
                    &raw mut (*this).__map,
                    &mut allocator_traits::<RecyclingZoneAllocator<_Tp>>::allocate::<_Tp>(a, N),
                );
                // Done allocating, reorder capacity
                let mut pt = *SplitBufferRecyclingZoneAllocator::<*mut _Tp>::front(&raw mut (*this).__map);
                SplitBufferRecyclingZoneAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
                SplitBufferRecyclingZoneAllocator::<*mut _Tp>::emplace_back(&raw mut (*this).__map, &raw mut pt);
            }
        } else {
            rt::scoped!(
                SplitBufferRecyclingZoneAllocator<*mut _Tp>,
                buf = SplitBufferRecyclingZoneAllocator::<*mut _Tp>::with_cap(
                    2usize
                        .wrapping_mul(SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::capacity(
                            &raw const (*this).__map.base
                        ))
                        .max(1),
                    SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::size(&raw const (*this).__map.base),
                    *SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::__get_allocator(
                        &raw mut (*this).__map.base
                    )
                )
            );
            rt::scoped!(
                unique_ptr_2<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>,
                hold = unique_ptr_2::<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>::with_p_move(
                    allocator_traits::<RecyclingZoneAllocator<_Tp>>::allocate::<_Tp>(a, N),
                    __allocator_destructor::<RecyclingZoneAllocator<_Tp>>::new(a, N)
                )
            );
            SplitBufferRecyclingZoneAllocator::<*mut _Tp>::emplace_back(
                &raw mut buf,
                &mut unique_ptr_2::<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>::get(
                    &raw const hold,
                ),
            );
            unique_ptr_2::<*mut _Tp, __allocator_destructor<RecyclingZoneAllocator<_Tp>>, _Tp>::release(&raw mut hold);
            let mut i = SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::end(&raw mut (*this).__map.base);
            while i
                != SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::begin_mut(&raw mut (*this).__map.base)
            {
                i = i.sub(1);
                SplitBufferRecyclingZoneAllocator::<*mut _Tp>::emplace_front(&raw mut buf, i);
            }
            SplitBufferRecyclingZoneAllocator::<*mut _Tp>::__swap_without_allocator(
                &raw mut (*this).__map,
                &raw mut buf,
            );
        }
    }

    pub unsafe fn pop_front<const N: usize>(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_sub(1);
        (*this).__start = (*this).__start.wrapping_add(1);
        Self::__maybe_remove_front_spare::<N>(this, true);
    }

    pub unsafe fn pop_back<const N: usize>(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"deque:2206: libc++ Hardening assertion !empty() failed: deque::pop_back called on an empty deque\n"
                    .as_ptr()
            )
        );
        Self::size(this).wrapping_add((*this).__start).wrapping_sub(1);
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_sub(1);
        Self::__maybe_remove_back_spare::<N>(this, true);
    }

    #[inline]
    pub unsafe fn clear<const N: usize, const M: isize>(this: *mut Self) {
        let a = Self::__alloc(this);
        *Self::__size_mut(this) = 0;
        while SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::size(&raw const (*this).__map.base) > 2 {
            allocator_traits::<RecyclingZoneAllocator<_Tp>>::deallocate::<_Tp>(
                a,
                *SplitBufferRecyclingZoneAllocator::<*mut _Tp>::front(&raw mut (*this).__map),
                N,
            );
            SplitBufferRecyclingZoneAllocator::<*mut _Tp>::pop_front(&raw mut (*this).__map);
        }
        match SplitBufferPointerLayoutPtrRecyclingZoneAllocator::<*mut _Tp>::size(&raw const (*this).__map.base) {
            1 => {
                (*this).__start = (M / 2) as usize;
            }
            2 => {
                (*this).__start = N;
            }
            _ => {}
        }
    }
}

pub trait Clear: Sized {
    unsafe fn clear(this: *mut Self);
}

impl<_Tp: Copy, const N: usize, const M: isize> Destroy<(), (), (), N, M, 0> for deque<_Tp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { deque::<_Tp>::destroy::<N, M>(this) }
}

impl<_Tp: Copy> Size for deque<_Tp> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { deque::<_Tp>::size(this) }
}

#[cfg(feature = "v8")]
rt::forward!(deque<pair<Tagged<String>, i32>> as NewMove: new_move(__c: *mut Self) -> Self = deque::<pair<Tagged<String>, i32>>::new_move);

impl<_Tp: Copy, const N: usize> Back<_Tp, N> for deque<_Tp> {
    #[inline(always)]
    unsafe fn back(this: *mut Self) -> *mut _Tp { deque::<_Tp>::back_mut::<N>(this) }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, const N: usize> PushBack<*mut _Tp, N> for deque<_Tp>
where
    SplitBufferConstructTransaction<*mut _Tp, allocator<*mut _Tp>, SplitBufferAllocator<*mut _Tp>>: rt::Destroy,
    SplitBufferAllocator<*mut _Tp>: rt::Destroy,
    unique_ptr_2<*mut _Tp, __allocator_destructor<allocator<_Tp>>, _Tp>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, __v: *mut _Tp) { deque::<_Tp>::push_back_move_2::<N>(this, __v) }
}

impl deque<pair<usize, usize>> {
    #[cfg(feature = "v8")]
    pub unsafe fn emplace_back_2<T: Copy, _Args0: Copy>(
        this: *mut Self,
        __args: *mut T,
        __args_2: *mut usize,
    ) -> *mut pair<usize, usize>
    where
        *mut pair<usize, usize>: ConstructAt<T, usize, _Args0, *mut usize>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<32>(this) == 0 {
            Self::__add_back_capacity::<32>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<pair<usize, usize>>>::construct_ptr_ref::<
            allocator<pair<usize, usize>>,
            pair<usize, usize>,
            T,
            usize,
            _Args0,
            *mut usize,
        >(*a, Self::end_mut::<32>(this).deref(), *__args, *__args_2);
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*DequeIteratorUsize::dec::<32>(&mut Self::end_mut::<32>(this))).deref()
    }
}

#[cfg(feature = "v8")]
impl deque<HeapGraphEdge> {
    pub unsafe fn emplace_back_heap_graph_edge_type<T: Copy>(
        this: *mut Self,
        __args: *mut HeapGraphEdgeType,
        __args_2: *mut T,
        __args_3: *mut *mut HeapEntry,
        __args_4: *mut *mut HeapEntry,
    ) -> *mut HeapGraphEdge
    where
        *mut HeapGraphEdge: ConstructAtI32WithNa<HeapGraphEdgeType, T, *mut HeapEntry, *mut HeapEntry, (), (), 0>,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__add_back_capacity::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<HeapGraphEdge>>::construct_0_allocator::<
            HeapGraphEdgeType,
            T,
            *mut HeapEntry,
            *mut HeapEntry,
            *mut HeapGraphEdgeType,
            *mut T,
            *mut HeapEntry,
            *mut *mut HeapEntry,
        >(*a, Self::end_mut::<21>(this).deref(), *__args, *__args_2, *__args_3, *__args_4);
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<HeapGraphEdge, *mut HeapGraphEdge, *mut *mut HeapGraphEdge>::dec::<21>(
            &mut Self::end_mut::<21>(this),
        ))
        .deref()
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> DequeRecyclingZoneAllocator<SnapshotTableSnapshotData<T, U>> {
    pub unsafe fn emplace_back(
        this: *mut Self,
        __args: *mut *mut SnapshotTableSnapshotData<T, U>,
        __args_2: *mut usize,
    ) -> *mut SnapshotTableSnapshotData<T, U>
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<T, U>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<T, U>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<T, U>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<T, U>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<T, U>>>,
            SnapshotTableSnapshotData<T, U>,
        >: rt::Destroy,
    {
        let a = Self::__alloc(this);
        if Self::__back_spare::<16>(this) == 0 {
            Self::__add_back_capacity::<16>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<RecyclingZoneAllocator<SnapshotTableSnapshotData<T, U>>>::construct_ptr_ref::<
            *mut RecyclingZoneAllocator<SnapshotTableSnapshotData<T, U>>,
            SnapshotTableSnapshotData<T, U>,
            *mut SnapshotTableSnapshotData<T, U>,
            usize,
            *mut *mut SnapshotTableSnapshotData<T, U>,
            usize,
        >(a, Self::end_mut::<16>(this).deref(), *__args, *__args_2);
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<
            SnapshotTableSnapshotData<T, U>,
            *mut SnapshotTableSnapshotData<T, U>,
            *mut *mut SnapshotTableSnapshotData<T, U>,
        >::dec::<16>(&mut Self::end_mut::<16>(this)))
        .deref()
    }
}

#[cfg(feature = "torque_base")]
rt::forward!(deque<string> as Clear: clear(this: *mut Self) = deque::<string>::clear_string);
#[cfg(feature = "torque_base")]
rt::forward!(deque<*mut Block> as Clear: clear(this: *mut Self) = deque::<*mut Block>::clear_block);

#[inline]
pub unsafe fn swap<T: Copy>(
    __x: *mut deque<unique_ptr<T, default_delete<T>>>,
    __y: *mut deque<unique_ptr<T, default_delete<T>>>,
) {
    deque::<unique_ptr<T, default_delete<T>>>::swap(__x, __y);
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/deque.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
