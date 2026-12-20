// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/span

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe::New;
use crate::lib::iterator;
use crate::lib::absl::types::internal::span::Data;
use crate::lib::array::array;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::hashing::{Begin, End};
use crate::src::base::unique_array::{NewWithFirst, Subspan};
use crate::src::compiler::graph_assembler;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::TestBodyKeyData;
#[cfg(feature = "v8")]
use crate::lib::fwd::DYNAMIC_EXTENT;
#[cfg(feature = "v8")]
use crate::lib::ranges::{DATA, SIZE};
#[cfg(feature = "v8")]
use crate::src::base::vector::{ConstVector, Vector};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer, EmitProjectionReducer,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::branch_elimination_reducer::KnownCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{OpIndex, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::KeyData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMapEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableSnapshot;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Undefined;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::union::Union3;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::snapshot_table::{LogEntry, NoKeyData, SnapshotTableEntryNoKeyData};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_2<_Tp, const EXTENT: usize, T = *mut _Tp> {
    pub __data: T,
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy> span_2<_Tp, 0> {
    #[inline]
    pub unsafe fn with_first(__first: *mut _Tp, __count: usize) -> Self {
        let this = Self { __data: __first, _of: PhantomData };
        rt::check!(0 == __count, __libcpp_verbose_abort(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl<_Tp: Copy, const EXTENT: usize> span_2<_Tp, EXTENT, *const _Tp> {
    #[inline]
    pub unsafe fn new(__arr: *const [_Tp; EXTENT]) -> Self { Self { __data: __arr as *const _Tp, _of: PhantomData } }
}

impl<_Tp: Copy, const EXTENT: usize> span_2<_Tp, EXTENT> {
    #[inline]
    pub unsafe fn new(__arr: *mut [_Tp; EXTENT]) -> Self { Self { __data: __arr as *mut _Tp, _of: PhantomData } }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<*mut _Tp> { __wrap_iter::with_value(self.data().add(self.size())) }
}

impl<_Tp: Copy, const EXTENT: usize, T: Copy> span_2<_Tp, EXTENT, T> {
    #[inline]
    pub unsafe fn size(self) -> usize { EXTENT }

    #[inline]
    pub unsafe fn data(self) -> T { self.__data }

    /// [span.iter], span iterator support
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<T> { __wrap_iter::with_value(self.data()) }
}

impl<_Tp: Copy> span_2<_Tp, 128, *const _Tp> {
    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<*const _Tp> { __wrap_iter::with_value(self.data().add(self.size())) }
}

impl<T: Copy, _Tp: Copy, const EXTENT: usize> Begin<__wrap_iter<T>> for span_2<_Tp, EXTENT, T> {
    #[inline(always)]
    unsafe fn begin(this: Self) -> __wrap_iter<T> { span_2::<_Tp, EXTENT, T>::begin(this) }
}

impl<_Tp: Copy> End<__wrap_iter<*const _Tp>> for span_2<_Tp, 128, *const _Tp> {
    #[inline(always)]
    unsafe fn end(this: Self) -> __wrap_iter<*const _Tp> { span_2::<_Tp, 128, *const _Tp>::end(this) }
}

impl<_Tp: Copy, const EXTENT: usize> End<__wrap_iter<*mut _Tp>> for span_2<_Tp, EXTENT> {
    #[inline(always)]
    unsafe fn end(this: Self) -> __wrap_iter<*mut _Tp> { <span_2<_Tp, EXTENT>>::end(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span<_Tp, T = *mut _Tp> {
    pub __data: T,
    pub __size: usize,
    pub _of: PhantomData<_Tp>,
}

#[cfg(feature = "unittests")]
pub type SpanSnapshotTableSnapshot =
    span<SnapshotTableSnapshot<bool, TestBodyKeyData>, *const SnapshotTableSnapshot<bool, TestBodyKeyData>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshot_2 =
    span<SnapshotTableSnapshot<OpIndex, KeyData>, *const SnapshotTableSnapshot<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshot_3 =
    span<SnapshotTableSnapshot<OpIndex, VariableData>, *const SnapshotTableSnapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshot_4 = span<
    SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *const SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshot_5 = span<
    SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>,
    *const SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshot_6 =
    span<SnapshotTableSnapshot<*mut ValueNode, ObjectField>, *const SnapshotTableSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type SpanLayeredHashMapEntry = span<
    LayeredHashMapEntry<
        KnownCondition<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "v8")]
pub type SpanLayeredHashMapEntry_2 = span<
    LayeredHashMapEntry<
        KnownCondition<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type SpanLayeredHashMapEntry_3 = span<
    LayeredHashMapEntry<
        KnownCondition<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type SpanLogEntry = span<LogEntry<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>>;

#[cfg(feature = "v8")]
pub type SpanSmi = span<V<Union3<Smi, HeapNumber, Undefined>>>;

impl<_Tp: Copy> span<_Tp> {
    /// [span.cons], span constructors, copy, assignment, and destructor
    #[inline]
    pub unsafe fn new() -> Self { Self { __data: ptr::null_mut(), __size: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn with_first(__first: *mut _Tp, __count: usize) -> Self {
        let this = Self { __data: __first, __size: __count, _of: PhantomData };
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn from_arr<const SZ: usize>(__arr: *mut [_Tp; SZ]) -> Self {
        Self { __data: __arr as *mut _Tp, __size: SZ, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_array_mut<const SZ: usize, T: Copy>(__arr: *mut T) -> Self
    where
        T: Data<*mut T, *mut _Tp>,
    {
        Self { __data: <T as Data<*mut T, *mut _Tp>>::data(__arr), __size: SZ, _of: PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_value(__r: Vector<_Tp>) -> Self {
        Self { __data: DATA.call_2::<_, *mut _Tp>(__r), __size: SIZE.call_value(__r), _of: PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_value_ref<T: Copy>(__r: *mut T) -> Self
    where
        T: Data<*mut T, *mut _Tp> + Size,
    {
        Self { __data: DATA.call::<_, *mut _Tp, T>(__r), __size: SIZE.call_value_ref(__r), _of: PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == DYNAMIC_EXTENT {
            return Self::with_first(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::with_first(self.data().add(__offset), __count)
    }

    #[inline]
    pub unsafe fn index(self, __idx: usize) -> *mut _Tp {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data.add(__idx)
    }

    #[inline]
    pub unsafe fn front(self) -> *mut _Tp {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data.add(0)
    }

    #[inline]
    pub unsafe fn back(self) -> *mut _Tp {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
            )
        );
        self.__data.add(self.size().wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<*mut _Tp> { __wrap_iter::with_value(self.data().add(self.size())) }
}

impl<_Tp: Copy> span<_Tp, *const _Tp> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data: ptr::null(), __size: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn with_first(__first: *const _Tp, __count: usize) -> Self {
        let this = Self { __data: __first, __size: __count, _of: PhantomData };
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn with_first_ptr(__first: *mut _Tp, __count: usize) -> Self {
        let this = Self { __data: __first, __size: __count, _of: PhantomData };
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn from_arr<const SZ: usize>(__arr: *const [_Tp; SZ]) -> Self {
        Self { __data: __arr as *const _Tp, __size: SZ, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_array_mut<const SZ: usize>(__arr: *mut array<_Tp, SZ>) -> Self {
        Self { __data: array::data_mut(__arr), __size: SZ, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from_array<const SZ: usize>(__arr: *const array<_Tp, SZ>) -> Self {
        Self { __data: array::data(__arr), __size: SZ, _of: PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_value_2(__r: ConstVector<_Tp>) -> Self {
        Self { __data: DATA.call_2(__r), __size: SIZE.call_value(__r), _of: PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_value(__r: Vector<_Tp>) -> Self {
        Self { __data: DATA.call_2::<_, *mut _Tp>(__r), __size: SIZE.call_value(__r), _of: PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_value_vector(__r: *mut vector<_Tp, allocator<_Tp>>) -> Self {
        Self {
            __data: DATA.call::<_, *mut _Tp, vector<_Tp, allocator<_Tp>>>(__r),
            __size: SIZE.call_value_ref(__r),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_span(__other: span<_Tp>) -> Self {
        Self { __data: __other.data(), __size: __other.size(), _of: PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == DYNAMIC_EXTENT {
            return Self::with_first(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::with_first(self.data().add(__offset), __count)
    }

    #[inline]
    pub unsafe fn size_bytes(self) -> usize { self.__size.wrapping_mul(size_of::<_Tp>()) }

    #[inline]
    pub unsafe fn index(self, __idx: usize) -> *const _Tp {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data.add(__idx)
    }

    #[inline]
    pub unsafe fn front(self) -> *const _Tp {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
            )
        );
        self.__data.add(0)
    }

    #[inline]
    pub unsafe fn back(self) -> *const _Tp {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
            )
        );
        self.__data.add(self.size().wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<*const _Tp> { __wrap_iter::with_value(self.data().add(self.size())) }
}

impl<T: Copy> span<i32, T> {
    #[inline]
    pub unsafe fn from_span_3(__other: span_2<i32, 3, T>) -> Self {
        Self { __data: __other.data(), __size: __other.size(), _of: PhantomData }
    }
}

impl<_Tp: Copy, T: Copy> span<_Tp, T> {
    #[inline]
    pub unsafe fn first(self, __count: usize) -> Self
    where
        Self: NewWithFirst<T>,
    {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:485: libc++ Hardening assertion __count <= size() failed: span<T>::first(count): count out of range\n".as_ptr()));
        <Self as NewWithFirst<T>>::new(self.data(), __count)
    }

    #[inline]
    pub unsafe fn size(self) -> usize { self.__size }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size == 0 }

    #[inline]
    pub unsafe fn data(self) -> T { self.__data }

    /// [span.iter], span iterator support
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<T> { __wrap_iter::with_value(self.data()) }
}

impl<_Tp: Copy> New for span<_Tp, *const _Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { span::<_Tp, *const _Tp>::new() }
}

impl<_Tp: Copy> NewWithFirst<*mut _Tp> for span<_Tp> {
    #[inline(always)]
    unsafe fn new(__first: *mut _Tp, __count: usize) -> Self { <span<_Tp>>::with_first(__first, __count) }
}

impl<_Tp: Copy> NewWithFirst<*const _Tp> for span<_Tp, *const _Tp> {
    #[inline(always)]
    unsafe fn new(__first: *const _Tp, __count: usize) -> Self { span::<_Tp, *const _Tp>::with_first(__first, __count) }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> Subspan for span<_Tp> {
    #[inline(always)]
    unsafe fn subspan(this: Self, __offset: usize, __count: usize) -> Self {
        <span<_Tp>>::subspan(this, __offset, __count)
    }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> Subspan for span<_Tp, *const _Tp> {
    #[inline(always)]
    unsafe fn subspan(this: Self, __offset: usize, __count: usize) -> Self {
        span::<_Tp, *const _Tp>::subspan(this, __offset, __count)
    }
}

impl<_Tp: Copy, T: Copy> graph_assembler::Size for span<_Tp, T> {
    #[inline(always)]
    unsafe fn size(this: Self) -> usize { span::<_Tp, T>::size(this) }
}

impl<T: Copy, _Tp: Copy> iterator::Data<T> for span<_Tp, T> {
    #[inline(always)]
    unsafe fn data(this: Self) -> T { span::<_Tp, T>::data(this) }
}

impl<T: Copy, _Tp: Copy> Begin<__wrap_iter<T>> for span<_Tp, T> {
    #[inline(always)]
    unsafe fn begin(this: Self) -> __wrap_iter<T> { span::<_Tp, T>::begin(this) }
}

impl<_Tp: Copy> End<__wrap_iter<*const _Tp>> for span<_Tp, *const _Tp> {
    #[inline(always)]
    unsafe fn end(this: Self) -> __wrap_iter<*const _Tp> { span::<_Tp, *const _Tp>::end(this) }
}

impl<_Tp: Copy> End<__wrap_iter<*mut _Tp>> for span<_Tp> {
    #[inline(always)]
    unsafe fn end(this: Self) -> __wrap_iter<*mut _Tp> { <span<_Tp>>::end(this) }
}
