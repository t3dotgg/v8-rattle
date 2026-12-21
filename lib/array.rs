// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::imports::__libcpp_verbose_abort;
use crate::include::v8_maybe::New;
use crate::lib::algorithm::{equal_wrap_iter, fill_n};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::utility::{
    __empty, integer_sequence_1, integer_sequence_2, integer_sequence_3, integer_sequence_4, integer_sequence_5, pair,
};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithDestructor;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::PublishTrackingInterface;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::Register;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator::LifetimePosition;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::simd_shuffle::CanonicalShuffle;
#[cfg(feature = "v8")]
use crate::src::compiler::branch_elimination::BranchCondition;
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::{FocusedTree, PersistentMap};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::integer_sequence_6;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, Handle};
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::wasm::constant_expression_interface::{ConstantExpressionInterface, ConstantExpressionInterfaceValue};
#[cfg(feature = "v8")]
use crate::src::wasm::decoder::FullValidationTag;
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::{DecodingMode, EmptyInterface, WasmFullDecoder};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
use crate::test_::unittests::compiler::turboshaft_compare_combine_unittest;
#[cfg(not(feature = "libv8.so"))]
use crate::opaque::StrongMemberTag;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::member::BasicMember;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::index::{V, Word32};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_ast::CharacterRange;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array<_Tp, const SIZE: usize> {
    pub __elems: [_Tp; SIZE],
}

#[cfg(feature = "v8")]
pub type array_32 = array<Ptr<FocusedTree<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>, 32>;

#[cfg(feature = "v8")]
pub type array_32_2 = array<Ptr<FocusedTree<pair<Ptr<Node>, usize>, BranchCondition>>, 32>;

#[cfg(feature = "v8")]
pub type array_32_3 = array<Ptr<FocusedTree<pair<Ptr<Node>, usize>, NodeWithType>>, 32>;

#[cfg(feature = "v8")]
pub type array_32_4 = array<Ptr<FocusedTree<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>, 32>;

#[cfg(feature = "v8")]
pub type array_32_5 = array<Ptr<FocusedTree<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>, 32>;

#[cfg(feature = "unittests")]
pub type array_16 = array<BasicMember<GCedWithDestructor, StrongMemberTag, DijkstraWriteBarrierPolicy>, 16>;

impl<_Tp: Copy, const SIZE: usize> array<_Tp, SIZE> {
    #[inline]
    pub unsafe fn new_2() -> Self
    where
        _Tp: New,
    {
        Self {
            __elems: {
                rt::local!(v, [_Tp; SIZE]);
                rt::construct_array(v.cast::<_Tp>(), rt::len(v), |e_2| *e_2.m() = <_Tp as New>::new());
                *v
            },
        }
    }

    #[inline]
    pub unsafe fn construct(&self)
    where
        _Tp: New,
    {
        rt::construct_array(self.__elems.p().cast::<_Tp>(), rt::len(self.__elems.p()), |e_1| {
            *e_1.m() = <_Tp as New>::new()
        });
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        _Tp: rt::Destroy,
    {
        rt::destroy_array(self.__elems.p().cast::<_Tp>(), rt::len(self.__elems.p()));
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        _Tp: New,
    {
        Self {
            __elems: {
                let mut v = rt::room::<[_Tp; SIZE]>();
                rt::construct_array(v.p().cast::<_Tp>(), rt::len(v.p()), |e_2| *e_2.m() = <_Tp as New>::new());
                v
            },
        }
    }

    /// No explicit construct/copy/destroy for aggregate type
    #[inline]
    pub unsafe fn fill(&self, __u: Ptr<_Tp>) { fill_n::<_, usize, _>(self.data_mut(), SIZE, __u); }

    /// iterators:
    #[inline]
    pub unsafe fn begin_mut(&self) -> __wrap_iter<Ptr<_Tp>> { __wrap_iter::with_value(self.data_mut()) }

    #[inline]
    pub unsafe fn begin(&self) -> __wrap_iter<Ptr<_Tp>> { __wrap_iter::with_value(self.data()) }

    #[inline]
    pub unsafe fn end_mut(&self) -> __wrap_iter<Ptr<_Tp>> { __wrap_iter::with_value(self.data_mut().add(SIZE)) }

    #[inline]
    pub unsafe fn end(&self) -> __wrap_iter<Ptr<_Tp>> { __wrap_iter::with_value(self.data().add(SIZE)) }

    /// capacity:
    #[inline]
    pub unsafe fn size_2(&self) -> usize { SIZE }

    #[inline]
    pub unsafe fn size(self) -> usize { SIZE }

    /// element access:
    #[inline]
    pub unsafe fn index_mut(&self, __n: usize) -> Ptr<_Tp> {
        rt::check!(
            __n < SIZE,
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr() as *mut i8
            )
        );
        self.__elems.p().cast::<_Tp>().add(__n)
    }

    #[inline]
    pub unsafe fn index(&self, __n: usize) -> Ptr<_Tp> {
        rt::check!(
            __n < SIZE,
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr() as *mut i8
            )
        );
        self.__elems.p().cast::<_Tp>().add(__n)
    }

    #[inline]
    pub unsafe fn at_mut(&self, __n: usize) -> Ptr<_Tp> {
        if __n >= SIZE {
            __throw_out_of_range_2(c"array::at".p());
        }
        self.__elems.p().cast::<_Tp>().add(__n)
    }

    #[inline]
    pub unsafe fn at(&self, __n: usize) -> Ptr<_Tp> {
        if __n >= SIZE {
            __throw_out_of_range_2(c"array::at".p());
        }
        self.__elems.p().cast::<_Tp>().add(__n)
    }

    #[inline]
    pub unsafe fn data_mut(&self) -> Ptr<_Tp> { self.__elems.p().cast() }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<_Tp> { self.__elems.p().cast() }
}

#[cfg(feature = "v8")]
pub type array_256 = array<
    Option<
        unsafe fn(
            *mut WasmFullDecoder<
                FullValidationTag,
                ConstantExpressionInterface,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
            WasmOpcode,
        ) -> i32,
    >,
    256,
>;

#[cfg(feature = "v8")]
pub type array_256_2 = array<
    Option<
        unsafe fn(
            *mut WasmFullDecoder<FullValidationTag, EmptyInterface, { DecodingMode::FunctionBody as u32 }>,
            WasmOpcode,
        ) -> i32,
    >,
    256,
>;

#[cfg(feature = "unittests")]
pub type array_256_3 = array<
    Option<
        unsafe fn(
            *mut WasmFullDecoder<FullValidationTag, PublishTrackingInterface, { DecodingMode::FunctionBody as u32 }>,
            WasmOpcode,
        ) -> i32,
    >,
    256,
>;

#[cfg(feature = "v8")]
pub type array_53 = array<pair<array<u8, 16>, CanonicalShuffle>, 53>;

#[cfg(feature = "v8")]
pub type array_10 = array<pair<DirectHandle<String>, Ptr<f64>>, 10>;

#[cfg(feature = "unittests")]
pub type array_31 = array<pair<CanonicalShuffle, array<u8, 16>>, 31>;

#[cfg(feature = "unittests")]
pub type array_34 = array<pair<CanonicalShuffle, array<u8, 8>>, 34>;

pub type array_17 = array<UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>, 17>;

#[cfg(feature = "v8")]
pub type array_1 = array<DirectHandle<Object, Handle<Object>>, 1>;

#[cfg(feature = "v8")]
pub type array_2 = array<DirectHandle<Object, Handle<Object>>, 2>;

#[cfg(feature = "unittests")]
pub type array_3 = array<DirectHandle<Object, Handle<Object>>, 3>;

#[cfg(feature = "unittests")]
pub type array_4 = array<DirectHandle<Object, Handle<Object>>, 4>;

#[cfg(feature = "unittests")]
rt::forward!(array_16 as turboshaft_compare_combine_unittest::New: new() -> Self = Self::new_2);
#[cfg(feature = "unittests")]
rt::forward!(array<DirectHandle<Map>, 7> as turboshaft_compare_combine_unittest::New: new() -> Self = Self::new_2);
#[cfg(feature = "v8")]
rt::forward!(array<LifetimePosition, 32> as turboshaft_compare_combine_unittest::New: new() -> Self = Self::new_2);
#[cfg(feature = "unittests")]
rt::forward!(array<V<Word32>, 5> as turboshaft_compare_combine_unittest::New: new() -> Self = Self::new_2);
#[cfg(feature = "unittests")]
rt::forward!(array<V<Word32>, 6> as turboshaft_compare_combine_unittest::New: new() -> Self = Self::new_2);

#[cfg(feature = "v8")]
impl<T: Copy> turboshaft_compare_combine_unittest::New for array<T, 2>
where
    T: New,
{
    #[inline(always)]
    unsafe fn new() -> Self { array::<T, 2>::new() }
}

#[cfg(feature = "v8")]
impl<T: Copy> turboshaft_compare_combine_unittest::New for array<T, 4>
where
    T: New,
{
    #[inline(always)]
    unsafe fn new() -> Self { array::<T, 4>::new() }
}

#[cfg(feature = "unittests")]
rt::forward!(array<V<Word32>, 3> as turboshaft_compare_combine_unittest::New: new() -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(array<CharacterRange, 1> as turboshaft_compare_combine_unittest::New: new() -> Self = Self::new);

impl<_Tp: Copy, const SIZE: usize> rt::Destroy for array<_Tp, SIZE>
where
    _Tp: rt::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut array<_Tp, SIZE>) { array::<_Tp, SIZE>::destroy(&*this) }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct array_0_3<_Tp, const N: usize> {
    pub __elems: [__empty; N],
    pub _of: PhantomData<_Tp>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_0<_Tp, const N: usize> {
    pub __elems: [__empty; N],
    pub _of: PhantomData<_Tp>,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct array_0_2<_Tp> {
    pub __elems: [__empty; 8],
    pub _of: PhantomData<_Tp>,
}

impl<_Tp: Copy, const N: usize> array_0_3<_Tp, N> {
    #[inline]
    pub unsafe fn data(&self) -> Ptr<_Tp> { Ptr::null() }
}

impl<_Tp: Copy> array_0_2<_Tp> {
    #[inline]
    pub unsafe fn data(&self) -> Ptr<_Tp> { Ptr::null() }

    /// capacity:
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl<_Tp: Copy, const N: usize> array_0<_Tp, N> {
    #[inline]
    pub unsafe fn data(self) -> Ptr<_Tp> { Ptr::null() }

    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl<_Tp: Copy> array_0<_Tp, 1> {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<Ptr<_Tp>> { __wrap_iter::with_value(self.data()) }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<Ptr<_Tp>> { __wrap_iter::with_value(self.data()) }

    #[inline]
    pub unsafe fn index(self, p1: usize) -> Ptr<_Tp> {
        __libcpp_verbose_abort(c"%s".as_ptr(), c"array:434: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr() as *mut i8);
    }
}

#[inline]
pub unsafe fn eq<_Tp: Copy, const SIZE: usize>(__x: Ptr<array<_Tp, SIZE>>, __y: Ptr<array<_Tp, SIZE>>) -> bool {
    equal_wrap_iter(__x.begin(), __x.end(), __y.begin())
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get_mut<const IP: usize, const SIZE: usize>(__a: Ptr<array<Register, SIZE>>) -> Ptr<Register> {
    __a.__elems[IP].p()
}

#[inline]
pub unsafe fn get_value<const IP: usize, _Tp: Copy, const SIZE: usize>(__a: Ptr<array<_Tp, SIZE>>) -> Ptr<_Tp> {
    __a.__elems[IP].p()
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get<const IP: usize, const SIZE: usize>(__a: Ptr<array<Register, SIZE>>) -> Ptr<Register> {
    __a.__elems[IP].p()
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_1<_Tp: Copy>(__arr: Ptr<[_Tp; 1]>, p2: integer_sequence_1) -> array<_Tp, 1> {
    array::<_Tp, 1> { __elems: [__arr[0]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl<_Tp: Copy>(__arr: Ptr<[_Tp; 2]>, p2: integer_sequence_2<usize>) -> array<_Tp, 2> {
    array::<_Tp, 2> { __elems: [__arr[0], __arr[1]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_3<_Tp: Copy>(
    __arr: Ptr<[_Tp; 3]>,
    p2: integer_sequence_3<usize>,
) -> array<_Tp, 3> {
    array::<_Tp, 3> { __elems: [__arr[0], __arr[1], __arr[2]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_4<_Tp: Copy>(
    __arr: Ptr<[_Tp; 4]>,
    p2: integer_sequence_4<usize>,
) -> array<_Tp, 4> {
    array::<_Tp, 4> { __elems: [__arr[0], __arr[1], __arr[2], __arr[3]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_5<_Tp: Copy>(
    __arr: Ptr<[_Tp; 5]>,
    p2: integer_sequence_5<usize>,
) -> array<_Tp, 5> {
    array::<_Tp, 5> { __elems: [__arr[0], __arr[1], __arr[2], __arr[3], __arr[4]] }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __to_array_rvalue_impl_6<_Tp: Copy>(__arr: Ptr<[_Tp; 6]>, p2: integer_sequence_6) -> array<_Tp, 6> {
    array::<_Tp, 6> { __elems: [__arr[0], __arr[1], __arr[2], __arr[3], __arr[4], __arr[5]] }
}

#[inline]
pub unsafe fn to_array<_Tp: Copy>(__arr: Ptr<[_Tp; 1]>) -> array<_Tp, 1> {
    __to_array_rvalue_impl_1(__arr, rt::zeroed!(integer_sequence_1))
}

#[inline]
pub unsafe fn to_array_2<_Tp: Copy>(__arr: Ptr<[_Tp; 2]>) -> array<_Tp, 2> {
    __to_array_rvalue_impl(__arr, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn to_array_3<_Tp: Copy>(__arr: Ptr<[_Tp; 3]>) -> array<_Tp, 3> {
    __to_array_rvalue_impl_3(__arr, rt::zeroed!(integer_sequence_3<usize>))
}

#[inline]
pub unsafe fn to_array_4<_Tp: Copy>(__arr: Ptr<[_Tp; 4]>) -> array<_Tp, 4> {
    __to_array_rvalue_impl_4(__arr, rt::zeroed!(integer_sequence_4<usize>))
}

#[inline]
pub unsafe fn to_array_5<_Tp: Copy>(__arr: Ptr<[_Tp; 5]>) -> array<_Tp, 5> {
    __to_array_rvalue_impl_5(__arr, rt::zeroed!(integer_sequence_5<usize>))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn to_array_6<_Tp: Copy>(__arr: Ptr<[_Tp; 6]>) -> array<_Tp, 6> {
    __to_array_rvalue_impl_6(__arr, rt::zeroed!(integer_sequence_6))
}
