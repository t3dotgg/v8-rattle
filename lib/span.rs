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

use crate::experimental::redline::fast::scope;
use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_local_handle::{Data, Size};
use crate::lib::array::array;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::handles::handles::{DirectHandle, Handle};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducerBranchEliminationReducerGraphVisitor;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::TestBodyKeyData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_relaxed_simd_unittest::FMOperation;
#[cfg(feature = "v8")]
use crate::include::v8_context::Context;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::lib::fwd::DYNAMIC_EXTENT;
#[cfg(feature = "v8")]
use crate::lib::ranges::{DATA, SIZE};
#[cfg(feature = "v8")]
use crate::src::base::vector::{ConstVector, Vector};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::branch_elimination_reducer::KnownCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, FloatWithBits, OpIndex, V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{KeyData, MapMaskAndOr};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::layered_hash_map::LayeredHashMapEntry;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::VariableData;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableSnapshot;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::types::Type;
#[cfg(feature = "v8")]
use crate::src::maglev::hamt::HAMT;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_range::Range;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc_node_info::InputLocation;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::string;
#[cfg(feature = "v8")]
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
#[cfg(feature = "v8")]
use crate::src::objects::instruction_stream::InstructionStream;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::script::Script;
#[cfg(feature = "v8")]
use crate::src::objects::templates::FunctionTemplateInfo;
#[cfg(feature = "v8")]
use crate::src::objects::trusted_object::ExposedTrustedObject;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span_2<_Tp, const EXTENT: usize, T = *mut _Tp> {
    pub __data: T,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type SpanF64Const = span_2<f64, 128, *const f64>;

pub type SpanF32Const = span_2<f32, 128, *const f32>;

pub type SpanI32_128 = span_2<i32, 128, *const i32>;

pub type SpanI32_3 = span_2<i32, 3, *const i32>;

pub type SpanI64 = span_2<i64, 128, *const i64>;

pub type SpanIsize = span_2<isize, 128, *const isize>;

pub type SpanI16 = span_2<i16, 128, *const i16>;

pub type SpanI8 = span_2<i8, 128, *const i8>;

pub type SpanU8 = span_2<u8, 128, *const u8>;

pub type SpanU32 = span_2<u32, 128, *const u32>;

pub type SpanU64 = span_2<u64, 128, *const u64>;

pub type SpanUsize = span_2<usize, 128, *const usize>;

pub type SpanU16 = span_2<u16, 128, *const u16>;

impl<_Tp: Copy> span_2<_Tp, 0> {
    #[inline]
    pub unsafe fn with_first(__first: *mut _Tp, __count: usize) -> Self {
        let this = Self { __data: __first, _of: std::marker::PhantomData };
        rt::check!(0 == __count, __libcpp_verbose_abort(c"%s".as_ptr(), c"span:261: libc++ Hardening assertion _Extent == __count failed: size mismatch in span's constructor (iterator, len)\n".as_ptr()));
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:263: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }
}

impl<_Tp: Copy, const EXTENT: usize> span_2<_Tp, EXTENT, *const _Tp> {
    #[inline]
    pub unsafe fn new(__arr: *const [_Tp; EXTENT]) -> Self {
        Self { __data: __arr as *const _Tp, _of: std::marker::PhantomData }
    }
}

impl<_Tp: Copy, const EXTENT: usize> span_2<_Tp, EXTENT> {
    #[inline]
    pub unsafe fn from_array_ref(__arr: *mut [_Tp; EXTENT]) -> Self {
        Self { __data: __arr as *mut _Tp, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<*mut _Tp> { __wrap_iter::<*mut _Tp>::with_x(self.data().add(self.size())) }
}

impl<_Tp: Copy, const EXTENT: usize, T: Copy> span_2<_Tp, EXTENT, T> {
    #[inline]
    pub unsafe fn size(self) -> usize { EXTENT }

    #[inline]
    pub unsafe fn data(self) -> T { self.__data }

    /// [span.iter], span iterator support
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<T> { __wrap_iter::<T>::with_x(self.data()) }
}

impl<_Tp: Copy> span_2<_Tp, 128, *const _Tp> {
    #[inline]
    pub unsafe fn end_2(self) -> __wrap_iter<*const _Tp> {
        __wrap_iter::<*const _Tp>::with_x(self.data().add(self.size()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct span<_Tp, T = *mut _Tp> {
    pub __data: T,
    pub __size: usize,
    pub _of: std::marker::PhantomData<_Tp>,
}

pub type SpanUnitValue = span<optional<u32>, *const optional<u32>>;

pub type SpanString = span<basic_string<i8>, *const basic_string<i8>>;

pub type SpanStringViewBasicStringViewConst =
    span<basic_string_view<i8, CharTraitsI8>, *const basic_string_view<i8, CharTraitsI8>>;

#[cfg(feature = "v8")]
pub type SpanContext = span<Local<Context>, *const Local<Context>>;

#[cfg(feature = "v8")]
pub type SpanStringLocalConst = span<Local<String>, *const Local<String>>;

#[cfg(feature = "v8")]
pub type SpanValue = span<Local<Value>, *const Local<Value>>;

#[cfg(feature = "v8")]
pub type SpanAccessorInfo = span<DirectHandle<AccessorInfo>, *const DirectHandle<AccessorInfo>>;

#[cfg(feature = "v8")]
pub type SpanExposedTrustedObject = span<DirectHandle<ExposedTrustedObject>, *const DirectHandle<ExposedTrustedObject>>;

#[cfg(feature = "v8")]
pub type SpanFunctionTemplateInfo = span<DirectHandle<FunctionTemplateInfo>, *const DirectHandle<FunctionTemplateInfo>>;

#[cfg(feature = "v8")]
pub type SpanInstructionStream = span<DirectHandle<InstructionStream>, *const DirectHandle<InstructionStream>>;

#[cfg(feature = "v8")]
pub type SpanInterceptorInfo = span<DirectHandle<InterceptorInfo>, *const DirectHandle<InterceptorInfo>>;

#[cfg(feature = "v8")]
pub type SpanMapDirectHandleConst = span<DirectHandle<Map>, *const DirectHandle<Map>>;

#[cfg(feature = "v8")]
pub type SpanObject = span<DirectHandle<Object>, *const DirectHandle<Object>>;

#[cfg(feature = "v8")]
pub type SpanScript = span<DirectHandle<Script>, *const DirectHandle<Script>>;

#[cfg(feature = "v8")]
pub type SpanStringDirectHandleConst = span<DirectHandle<string::String>, *const DirectHandle<string::String>>;

#[cfg(feature = "v8")]
pub type SpanMapHandleConst = span<Handle<Map>, *const Handle<Map>>;

#[cfg(feature = "unittests")]
pub type SpanSnapshotTableSnapshotConst =
    span<SnapshotTableSnapshot<bool, TestBodyKeyData>, *const SnapshotTableSnapshot<bool, TestBodyKeyData>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshotConst_2 = span<SnapshotTableSnapshot<bool>, *const SnapshotTableSnapshot<bool>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshotConst_3 =
    span<SnapshotTableSnapshot<*const ValueNode>, *const SnapshotTableSnapshot<*const ValueNode>>;

#[cfg(feature = "unittests")]
pub type SpanSnapshotTableSnapshotConst_4 = span<SnapshotTableSnapshot<i32>, *const SnapshotTableSnapshot<i32>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshotConst_5 =
    span<SnapshotTableSnapshot<MapMaskAndOr>, *const SnapshotTableSnapshot<MapMaskAndOr>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshotConst_6 =
    span<SnapshotTableSnapshot<OpIndex, KeyData>, *const SnapshotTableSnapshot<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshotConst_7 =
    span<SnapshotTableSnapshot<OpIndex, VariableData>, *const SnapshotTableSnapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshotConst_8 = span<
    SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>,
    *const SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshotConst_9 = span<
    SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>,
    *const SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>,
>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshotConst_10 = span<SnapshotTableSnapshot<Type>, *const SnapshotTableSnapshot<Type>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshotConst_11 =
    span<SnapshotTableSnapshot<*mut ValueNode>, *const SnapshotTableSnapshot<*mut ValueNode>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshotConst_12 =
    span<SnapshotTableSnapshot<*mut ValueNode, ObjectField>, *const SnapshotTableSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshotConst_13 =
    span<SnapshotTableSnapshot<ValueType>, *const SnapshotTableSnapshot<ValueType>>;

#[cfg(feature = "v8")]
pub type SpanAny = span<V<Any>, *const V<Any>>;

#[cfg(feature = "unittests")]
pub type SpanWord32VConst = span<V<WordWithBits<32>>, *const V<WordWithBits<32>>>;

#[cfg(feature = "unittests")]
pub type SpanF64FMOperationConst = span<FMOperation<f64>, *const FMOperation<f64>>;

#[cfg(feature = "unittests")]
pub type SpanF32FMOperationConst = span<FMOperation<f32>, *const FMOperation<f32>>;

#[cfg(feature = "v8")]
pub type SpanValueNodePtrPair = span<pair<*mut ValueNode, InputLocation>>;

pub type SpanStringViewBasicStringView = span<basic_string_view<i8, CharTraitsI8>>;

#[cfg(feature = "unittests")]
pub type SpanLayeredHashMapEntry =
    span<LayeredHashMapEntry<KnownCondition<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshot = span<SnapshotTableSnapshot<OpIndex, KeyData>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshot_2 = span<SnapshotTableSnapshot<OpIndex, VariableData>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshot_3 = span<SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshot_4 = span<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>;

#[cfg(feature = "v8")]
pub type SpanSnapshotTableSnapshot_5 = span<SnapshotTableSnapshot<*mut ValueNode, ObjectField>>;

#[cfg(feature = "v8")]
pub type SpanFloat64 = span<V<FloatWithBits<64>>>;

#[cfg(feature = "v8")]
pub type SpanWord32V = span<V<WordWithBits<32>>>;

#[cfg(feature = "v8")]
pub type SpanWord64 = span<V<WordWithBits<64>>>;

#[cfg(feature = "v8")]
pub type SpanValueNodePtrHAMT = span<HAMT<*mut ValueNode, Range>>;

impl<_Tp: Copy> span<_Tp> {
    /// [span.cons], span constructors, copy, assignment, and destructor
    #[inline]
    pub unsafe fn new_2() -> Self {
        Self { __data: std::ptr::null_mut::<_Tp>(), __size: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_first_ptr(__first: *mut _Tp, __count: usize) -> Self {
        let this = Self { __data: __first, __size: __count, _of: std::marker::PhantomData };
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn from_arr_array_ref<const SZ: usize>(__arr: *mut [_Tp; SZ]) -> Self {
        Self { __data: __arr as *mut _Tp, __size: SZ, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_array<T: Copy, const SZ: usize>(__arr: *mut T) -> Self
    where
        T: Data<*mut T, *mut _Tp>,
    {
        Self { __data: <T as Data<*mut T, *mut _Tp>>::data(__arr), __size: SZ, _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_r(__r: Vector<_Tp>) -> Self {
        Self { __data: DATA.call_2::<_Tp>(__r), __size: SIZE.call_t::<_Tp>(__r), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_r_ref<T: Copy>(__r: *mut T) -> Self
    where
        T: Data<*mut T, *mut _Tp> + Size,
    {
        Self {
            __data: DATA.call::<*mut T, *mut _Tp, T>(__r),
            __size: SIZE.call_t_ref::<T>(__r),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn subspan_2(self, __offset: usize, __count: usize) -> Self {
        rt::check!(__offset <= self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:505: libc++ Hardening assertion __offset <= size() failed: span<T>::subspan(offset, count): offset out of range\n".as_ptr()));
        if __count == DYNAMIC_EXTENT {
            return Self::with_first_ptr(self.data().add(__offset), self.size().wrapping_sub(__offset));
        }
        rt::check!(__count <= self.size().wrapping_sub(__offset), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:509: libc++ Hardening assertion __count <= size() - __offset failed: span<T>::subspan(offset, count): offset + count out of range\n".as_ptr()));
        Self::with_first_ptr(self.data().add(__offset), __count)
    }

    #[inline]
    pub unsafe fn index_2(self, __idx: usize) -> *mut _Tp {
        rt::check!(__idx < self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:520: libc++ Hardening assertion __idx < size() failed: span<T>::operator[](index): index out of range\n".as_ptr()));
        self.__data.add(__idx)
    }

    #[inline]
    pub unsafe fn front_2(self) -> *mut _Tp {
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
    pub unsafe fn end_2(self) -> __wrap_iter<*mut _Tp> { __wrap_iter::<*mut _Tp>::with_x(self.data().add(self.size())) }
}

impl<_Tp: Copy> span<_Tp, *const _Tp> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data: std::ptr::null::<_Tp>(), __size: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn with_first(__first: *const _Tp, __count: usize) -> Self {
        let this = Self { __data: __first, __size: __count, _of: std::marker::PhantomData };
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn with_first_ptr_2(__first: *mut _Tp, __count: usize) -> Self {
        let this = Self { __data: __first, __size: __count, _of: std::marker::PhantomData };
        rt::check!(__count == 0 || !__first.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:442: libc++ Hardening assertion __count == 0 || std::to_address(__first) != nullptr failed: passed nullptr with non-zero length in span's constructor (iterator, len)\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn from_arr<const SZ: usize>(__arr: *const [_Tp; SZ]) -> Self {
        Self { __data: __arr as *const _Tp, __size: SZ, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_array_2<const SZ: usize>(__arr: *mut array<_Tp, SZ>) -> Self {
        Self { __data: array::<_Tp, SZ>::data(__arr), __size: SZ, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_array_arr<const SZ: usize>(__arr: *const array<_Tp, SZ>) -> Self {
        Self { __data: array::<_Tp, SZ>::data_const(__arr), __size: SZ, _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_r_2(__r: ConstVector<_Tp>) -> Self {
        Self { __data: DATA.call_3::<_Tp>(__r), __size: SIZE.call_t_2::<_Tp>(__r), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_r_3(__r: Vector<_Tp>) -> Self {
        Self { __data: DATA.call_2::<_Tp>(__r), __size: SIZE.call_t::<_Tp>(__r), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_r_vector_ref(__r: *mut vector<_Tp, allocator<_Tp>>) -> Self {
        Self {
            __data: DATA.call::<*mut vector<_Tp, allocator<_Tp>>, *mut _Tp, vector<_Tp, allocator<_Tp>>>(__r),
            __size: SIZE.call_t_ref::<vector<_Tp, allocator<_Tp>>>(__r),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_span(__other: span<_Tp>) -> Self {
        Self { __data: __other.data(), __size: __other.size(), _of: std::marker::PhantomData }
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
    pub unsafe fn back_2(self) -> *const _Tp {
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
    pub unsafe fn end(self) -> __wrap_iter<*const _Tp> {
        __wrap_iter::<*const _Tp>::with_x(self.data().add(self.size()))
    }
}

impl<T: Copy> span<i32, T> {
    #[inline]
    pub unsafe fn from_span_3(__other: span_2<i32, 3, T>) -> Self {
        Self { __data: __other.data(), __size: __other.size(), _of: std::marker::PhantomData }
    }
}

impl<_Tp: Copy, T: Copy> span<_Tp, T> {
    #[inline]
    pub unsafe fn first(self, __count: usize) -> Self
    where
        Self: New<T>,
    {
        rt::check!(__count <= self.size(), __libcpp_verbose_abort(c"%s".as_ptr(), c"span:485: libc++ Hardening assertion __count <= size() failed: span<T>::first(count): count out of range\n".as_ptr()));
        <Self as New<T>>::new(self.data(), __count)
    }

    #[inline]
    pub unsafe fn size(self) -> usize { self.__size }

    #[inline]
    pub unsafe fn empty(self) -> bool { self.__size == 0 }

    #[inline]
    pub unsafe fn data(self) -> T { self.__data }

    /// [span.iter], span iterator support
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<T> { __wrap_iter::<T>::with_x(self.data()) }
}

impl<_Tp: Copy> scope::New for span<_Tp, *const _Tp> {
    #[inline(always)]
    unsafe fn new() -> Self { span::<_Tp, *const _Tp>::new() }
}

pub trait New<_It>: Sized {
    unsafe fn new(__first: _It, __count: usize) -> Self;
}

impl<_Tp: Copy> New<*mut _Tp> for span<_Tp> {
    #[inline(always)]
    unsafe fn new(__first: *mut _Tp, __count: usize) -> Self { <span<_Tp>>::with_first_ptr(__first, __count) }
}

impl<_Tp: Copy> New<*const _Tp> for span<_Tp, *const _Tp> {
    #[inline(always)]
    unsafe fn new(__first: *const _Tp, __count: usize) -> Self { span::<_Tp, *const _Tp>::with_first(__first, __count) }
}
