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
use crate::lib::array::array;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer;
#[cfg(feature = "v8")]
use crate::lib::fwd::DYNAMIC_EXTENT;
#[cfg(feature = "v8")]
use crate::lib::ranges::{DATA, SIZE};
#[cfg(feature = "v8")]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer, EmitProjectionReducer,
};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::branch_elimination_reducer::KnownCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::V;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMapEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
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
pub struct span_2<_Tp, const EXTENT: usize> {
    pub __data: Ptr<_Tp>,
}

impl<_Tp: Copy> span_2<_Tp, 0> {
    #[inline]
    pub unsafe fn with_first(__first: Ptr<_Tp>, __count: usize) -> Self {
        let this = Self { __data: __first };
        rt::check!(0 == __count, __libcpp_verbose_abort(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr() as *mut i8));
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr() as *mut i8));
        this
    }
}

impl<_Tp: Copy, const EXTENT: usize> span_2<_Tp, EXTENT> {
    #[inline]
    pub unsafe fn new(__arr: Ptr<[_Tp; EXTENT]>) -> Self { Self { __data: __arr.cast() } }

    #[inline]
    pub unsafe fn size(self) -> usize { EXTENT }

    #[inline]
    pub unsafe fn data(self) -> Ptr<_Tp> { self.__data }

    /// [span.iter], span iterator support
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<Ptr<_Tp>> { __wrap_iter::with_value(self.data()) }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<Ptr<_Tp>> { __wrap_iter::with_value(self.data().add(self.size())) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span<_Tp> {
    pub __data: Ptr<_Tp>,
    pub __size: usize,
}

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
    pub unsafe fn new() -> Self { Self { __data: Ptr::null(), __size: 0 } }

    #[inline]
    pub unsafe fn with_first(__first: Ptr<_Tp>, __count: usize) -> Self {
        let this = Self { __data: __first, __size: __count };
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr() as *mut i8));
        this
    }

    #[inline]
    pub unsafe fn from_arr<const SZ: usize>(__arr: Ptr<[_Tp; SZ]>) -> Self { Self { __data: __arr.cast(), __size: SZ } }

    #[inline]
    pub unsafe fn from_array_mut<const SZ: usize>(__arr: Ptr<array<_Tp, SZ>>) -> Self {
        Self { __data: __arr.data_mut(), __size: SZ }
    }

    #[inline]
    pub unsafe fn from_array<const SZ: usize>(__arr: Ptr<array<_Tp, SZ>>) -> Self {
        Self { __data: __arr.data(), __size: SZ }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_value(__r: Vector<_Tp>) -> Self {
        Self { __data: DATA.call(__r), __size: SIZE.call_value_2(__r) }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_value_vector_ref(__r: Ptr<vector<_Tp, allocator<_Tp>>>) -> Self {
        Self { __data: DATA.call_vector(__r), __size: SIZE.call_value(__r) }
    }

    #[inline]
    pub unsafe fn from_span(__other: Self) -> Self { Self { __data: __other.data(), __size: __other.size() } }

    #[inline]
    pub unsafe fn first(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:485: libc++ Hardening assertion __count <= size() failed: span<T>::first(count): count out of range\n".as_ptr() as *mut i8));
        Self::with_first(self.data(), __count)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn subspan(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr() as *mut i8));
        if __count == DYNAMIC_EXTENT {
            return Self::with_first(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr() as *mut i8));
        Self::with_first(self.data().add(__offset), __count)
    }

    #[inline]
    pub unsafe fn size(self) -> usize { self.__size }

    #[inline]
    pub unsafe fn size_bytes(self) -> usize { self.__size.wrapping_mul(size_of::<_Tp>()) }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size == 0 }

    #[inline]
    pub unsafe fn index(self, __idx: usize) -> Ptr<_Tp> {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr() as *mut i8));
        self.__data.add(__idx)
    }

    #[inline]
    pub unsafe fn front(self) -> Ptr<_Tp> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"span:533: libc++ Hardening assertion !empty() failed: span<T>::front() on empty span\n".as_ptr()
                    as *mut i8
            )
        );
        self.__data.add(0)
    }

    #[inline]
    pub unsafe fn back(self) -> Ptr<_Tp> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"span:538: libc++ Hardening assertion !empty() failed: span<T>::back() on empty span\n".as_ptr()
                    as *mut i8
            )
        );
        self.__data.add(self.size().wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn data(self) -> Ptr<_Tp> { self.__data }

    /// [span.iter], span iterator support
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<Ptr<_Tp>> { __wrap_iter::with_value(self.data()) }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<Ptr<_Tp>> { __wrap_iter::with_value(self.data().add(self.size())) }
}

impl span<i32> {
    #[inline]
    pub unsafe fn from_span_3(__other: span_2<i32, 3>) -> Self {
        Self { __data: __other.data(), __size: __other.size() }
    }

    #[inline]
    pub unsafe fn last(self, __count: usize) -> Self {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:491: libc++ Hardening assertion __count <= size() failed: span<T>::last(count): count out of range\n".as_ptr() as *mut i8));
        Self::with_first(self.data().add(self.size()).offset((__count as isize).wrapping_neg()), __count)
    }
}

impl<_Tp: Copy> New for span<_Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { span::<_Tp>::new() }
}
