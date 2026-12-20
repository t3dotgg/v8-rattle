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
use crate::lib::iterator;
use crate::lib::absl::types::internal::span::Data;
use crate::lib::algorithm::{equal_wrap_iter, fill_n};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{Construct, UniquePtrArray_2};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string_view::string_view;
use crate::lib::utility::{
    __empty, integer_sequence, integer_sequence_1, integer_sequence_2, integer_sequence_4, integer_sequence_5, pair,
};
use crate::src::base::hashing;
use crate::src::compiler::graph_assembler;
use crate::src::compiler::graph_assembler::Index;
use crate::src::maglev::maglev_known_node_aspects;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithDestructor;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::PublishTrackingInterface;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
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
use crate::src::copies::lib::array::{
    Array0ExternalPointerTag, __to_array_rvalue_impl_2, __to_array_rvalue_impl_3, __to_array_rvalue_impl_5,
};
#[cfg(feature = "v8")]
use crate::src::copies::lib::utility::integer_sequence_6;
#[cfg(feature = "v8")]
use crate::src::handles::handles::DirectHandle;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_cse::{Begin, End};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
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
use crate::include::v8_value::Value;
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
pub type array_32 = array<*const FocusedTree<i32, PersistentMap<*mut Node, FieldOrElementValue>>, 32>;

#[cfg(feature = "v8")]
pub type array_32_2 = array<*const FocusedTree<pair<*mut Node, usize>, BranchCondition>, 32>;

#[cfg(feature = "v8")]
pub type array_32_3 = array<*const FocusedTree<pair<*mut Node, usize>, NodeWithType>, 32>;

#[cfg(feature = "v8")]
pub type array_32_4 = array<*const FocusedTree<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>, 32>;

#[cfg(feature = "v8")]
pub type array_32_5 = array<*const FocusedTree<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>, 32>;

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
                rt::construct_array(v as *mut _Tp, rt::len(v), |e_2| *e_2 = <_Tp as New>::new());
                *v
            },
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self)
    where
        _Tp: New,
    {
        rt::construct_array(&raw mut (*this).__elems as *mut _Tp, rt::len(&raw const (*this).__elems), |e_1| {
            *e_1 = <_Tp as New>::new()
        });
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        _Tp: rt::Destroy,
    {
        rt::destroy_array(&raw mut (*this).__elems as *mut _Tp, rt::len(&raw const (*this).__elems));
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        _Tp: New,
    {
        Self {
            __elems: {
                let mut v = rt::room::<[_Tp; SIZE]>();
                rt::construct_array(&raw mut v as *mut _Tp, rt::len(&raw const v), |e_2| *e_2 = <_Tp as New>::new());
                v
            },
        }
    }

    /// No explicit construct/copy/destroy for aggregate type
    #[inline]
    pub unsafe fn fill(this: *mut Self, __u: *const _Tp) { fill_n::<_, usize, _>(Self::data_mut(this), SIZE, __u); }

    /// iterators:
    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> __wrap_iter<*mut _Tp> { __wrap_iter::with_value(Self::data_mut(this)) }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter<*const _Tp> { __wrap_iter::with_value(Self::data(this)) }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> __wrap_iter<*mut _Tp> {
        __wrap_iter::with_value(Self::data_mut(this).add(SIZE))
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter<*const _Tp> {
        __wrap_iter::with_value(Self::data(this).add(SIZE))
    }

    /// capacity:
    #[inline]
    pub unsafe fn size_2(this: *const Self) -> usize { SIZE }

    #[inline]
    pub unsafe fn size(self) -> usize { SIZE }

    /// element access:
    #[inline]
    pub unsafe fn index_mut(this: *mut Self, __n: usize) -> *mut _Tp {
        rt::check!(
            __n < SIZE,
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems as *mut _Tp).add(__n)
    }

    #[inline]
    pub unsafe fn index(this: *const Self, __n: usize) -> *const _Tp {
        rt::check!(
            __n < SIZE,
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems as *const _Tp).add(__n)
    }

    #[inline]
    pub unsafe fn at_mut(this: *mut Self, __n: usize) -> *mut _Tp {
        if __n >= SIZE {
            __throw_out_of_range_2(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems as *mut _Tp).add(__n)
    }

    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const _Tp {
        if __n >= SIZE {
            __throw_out_of_range_2(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems as *const _Tp).add(__n)
    }

    #[inline]
    pub unsafe fn data_mut(this: *mut Self) -> *mut _Tp { &raw mut (*this).__elems as *mut _Tp }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const _Tp { &raw const (*this).__elems as *const _Tp }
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
pub type array_10 = array<pair<DirectHandle<String>, *mut f64>, 10>;

#[cfg(feature = "unittests")]
pub type array_31 = array<pair<CanonicalShuffle, array<u8, 16>>, 31>;

#[cfg(feature = "unittests")]
pub type array_34 = array<pair<CanonicalShuffle, array<u8, 8>>, 34>;

pub type array_17 = array<UniquePtrArray_2<[u8; 0], *mut u8>, 17>;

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

impl<_Tp: Copy, const SIZE: usize> Construct for array<_Tp, SIZE>
where
    _Tp: New,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { array::<_Tp, SIZE>::construct(this) }
}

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
    unsafe fn destroy(this: *mut array<_Tp, SIZE>) { array::destroy(this) }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, const SIZE: usize> Begin<_Tp> for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut _Tp> { array::<_Tp, SIZE>::begin_mut(this) }
}

impl<_Tp: Copy, const SIZE: usize> maglev_known_node_aspects::Begin<*const array<_Tp, SIZE>, __wrap_iter<*const _Tp>>
    for array<_Tp, SIZE>
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __wrap_iter<*const _Tp> { array::<_Tp, SIZE>::begin(this) }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, const SIZE: usize> End<_Tp> for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> __wrap_iter<*mut _Tp> { array::<_Tp, SIZE>::end_mut(this) }
}

impl<_Tp: Copy, const SIZE: usize> maglev_known_node_aspects::End<*const array<_Tp, SIZE>, __wrap_iter<*const _Tp>>
    for array<_Tp, SIZE>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __wrap_iter<*const _Tp> { array::<_Tp, SIZE>::end(this) }
}

impl<_Tp: Copy, const SIZE: usize> Size for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { array::<_Tp, SIZE>::size_2(this) }
}

impl<_Tp: Copy, const SIZE: usize> graph_assembler::Size for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn size(this: Self) -> usize { array::<_Tp, SIZE>::size(this) }
}

impl<_Tp: Copy, const SIZE: usize> Index<_Tp> for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn index(this: *mut Self, __n: usize) -> *mut _Tp { array::<_Tp, SIZE>::index_mut(this, __n) }
}

impl<_Tp: Copy, const SIZE: usize> Data<*mut array<_Tp, SIZE>, *mut _Tp> for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut _Tp { array::<_Tp, SIZE>::data_mut(this) }
}

impl<_Tp: Copy, const SIZE: usize> Data<*const array<_Tp, SIZE>, *const _Tp> for array<_Tp, SIZE> {
    #[inline(always)]
    unsafe fn data(this: *const Self) -> *const _Tp { array::<_Tp, SIZE>::data(this) }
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
    pub unsafe fn data(this: *mut Self) -> *mut _Tp { ptr::null_mut() }
}

impl<_Tp: Copy> array_0_2<_Tp> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut _Tp { ptr::null_mut() }

    /// capacity:
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl<_Tp: Copy, const N: usize> array_0<_Tp, N> {
    #[inline]
    pub unsafe fn data(self) -> *const _Tp { ptr::null() }

    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

impl<_Tp: Copy> array_0<_Tp, 1> {
    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<*const _Tp> { __wrap_iter::with_value(self.data()) }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<*const _Tp> { __wrap_iter::with_value(self.data()) }

    #[inline]
    pub unsafe fn index(self, p1: usize) -> *const _Tp {
        __libcpp_verbose_abort(c"%s".as_ptr(), c"array:434: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr());
    }
}

impl<_Tp: Copy, const N: usize> Data<*mut array_0_3<_Tp, N>, *mut _Tp> for array_0_3<_Tp, N> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut _Tp { array_0_3::<_Tp, N>::data(this) }
}

impl<_Tp: Copy> Data<*mut array_0_2<_Tp>, *mut _Tp> for array_0_2<_Tp> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut _Tp { array_0_2::<_Tp>::data(this) }
}

impl<_Tp: Copy, const N: usize> iterator::Data<*const _Tp> for array_0<_Tp, N> {
    #[inline(always)]
    unsafe fn data(this: Self) -> *const _Tp { array_0::<_Tp, N>::data(this) }
}

#[cfg(feature = "v8")]
rt::forward!(array_0_2<*mut ValueNode> as Begin<*mut ValueNode>: begin(this: *mut Self) -> __wrap_iter<*mut *mut ValueNode> = Self::begin);

impl<_Tp: Copy> hashing::Begin<__wrap_iter<*const _Tp>> for array_0<_Tp, 1> {
    #[inline(always)]
    unsafe fn begin(this: Self) -> __wrap_iter<*const _Tp> { array_0::<_Tp, 1>::begin(this) }
}

#[cfg(feature = "v8")]
rt::forward!(Array0ExternalPointerTag as hashing::Begin<__wrap_iter<*const u16>>: begin(this: Self) -> __wrap_iter<*const u16> = Self::begin);
#[cfg(feature = "v8")]
rt::forward!(array_0_2<*mut ValueNode> as End<*mut ValueNode>: end(this: *mut Self) -> __wrap_iter<*mut *mut ValueNode> = Self::end);

impl<_Tp: Copy> hashing::End<__wrap_iter<*const _Tp>> for array_0<_Tp, 1> {
    #[inline(always)]
    unsafe fn end(this: Self) -> __wrap_iter<*const _Tp> { array_0::<_Tp, 1>::end(this) }
}

#[cfg(feature = "v8")]
rt::forward!(Array0ExternalPointerTag as hashing::End<__wrap_iter<*const u16>>: end(this: Self) -> __wrap_iter<*const u16> = Self::end);
#[cfg(feature = "unittests")]
rt::forward!(array_0_3<NonTrivial, 8> as graph_assembler::Size: size(this: Self) -> usize = Self::size);

impl<_Tp: Copy> graph_assembler::Size for array_0_2<_Tp> {
    #[inline(always)]
    unsafe fn size(this: Self) -> usize { array_0_2::<_Tp>::size(this) }
}

impl<_Tp: Copy, const N: usize> graph_assembler::Size for array_0<_Tp, N> {
    #[inline(always)]
    unsafe fn size(this: Self) -> usize { array_0::<_Tp, N>::size(this) }
}

#[cfg(feature = "v8")]
rt::forward!(array_0_2<*mut Node> as Index<*mut Node>: index(this: *mut Self, p1: usize) -> *mut *mut Node = Self::index);

#[inline]
pub unsafe fn eq<_Tp: Copy, const SIZE: usize>(__x: *const array<_Tp, SIZE>, __y: *const array<_Tp, SIZE>) -> bool {
    equal_wrap_iter(array::begin(__x), array::end(__x), array::begin(__y))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get_mut<const IP: usize, const SIZE: usize>(__a: *mut array<Register, SIZE>) -> *mut Register {
    &raw mut (*__a).__elems[IP]
}

#[inline]
pub unsafe fn get_value<const IP: usize, _Tp: Copy, const SIZE: usize>(__a: *const array<_Tp, SIZE>) -> *const _Tp {
    &raw const (*__a).__elems[IP]
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get<const IP: usize, const SIZE: usize>(__a: *mut array<Register, SIZE>) -> *mut Register {
    &raw mut (*__a).__elems[IP]
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __to_array_rvalue_impl_6<_Tp: Copy>(__arr: *mut [_Tp; 6], p2: integer_sequence_6) -> array<_Tp, 6> {
    array::<_Tp, 6> { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl<_Tp: Copy>(__arr: *mut [_Tp; 2], p2: integer_sequence_2<usize>) -> array<_Tp, 2> {
    array::<_Tp, 2> { __elems: [(*__arr)[0], (*__arr)[1]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_4<_Tp: Copy>(
    __arr: *mut [_Tp; 4],
    p2: integer_sequence_4<usize>,
) -> array<_Tp, 4> {
    array::<_Tp, 4> { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3]] }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __to_array_rvalue_impl_1<T: Copy>(
    __arr: *mut [Local<T>; 1],
    p2: integer_sequence_1,
) -> array<Local<T>, 1> {
    array::<Local<T>, 1> { __elems: [(*__arr)[0]] }
}

#[cfg(feature = "unittests")]
rt::forward!(*const [string_view; 1] as ToArrayRvalueImplString<string_view>: __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_1) -> array<string_view, 1> = crate::test_::unittests::copies::lib::array::__to_array_rvalue_impl_1);
#[cfg(feature = "v8")]
rt::forward!(*const [string_view; 2] as ToArrayRvalueImplArithmeticOverflow<string_view>: __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_2<usize>) -> array<string_view, 2> = __to_array_rvalue_impl_2);
#[cfg(feature = "v8")]
rt::forward!(*const [string_view; 3] as ToArrayRvalueImpl<string_view>: __to_array_rvalue_impl(__arr: Self, p2: integer_sequence<usize>) -> array<string_view, 3> = __to_array_rvalue_impl_3);
#[cfg(feature = "v8")]
rt::forward!(*const [string_view; 4] as ToArrayRvalueImplDisambiguation<string_view>: __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_4<usize>) -> array<string_view, 4> = crate::src::copies::lib::array::__to_array_rvalue_impl_4);
#[cfg(feature = "v8")]
rt::forward!(*const [string_view; 5] as ToArrayRvalueImpl_2<string_view>: __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_5<usize>) -> array<string_view, 5> = __to_array_rvalue_impl_5);
#[cfg(feature = "v8")]
rt::forward!(*const [string_view; 6] as ToArrayRvalueImplArchInstResource<string_view>: __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_6) -> array<string_view, 6> = crate::src::copies::lib::array::__to_array_rvalue_impl_6);

#[cfg(feature = "v8")]
impl<_Tp: Copy> ToArrayRvalueImplArchInstResource<_Tp> for *mut [_Tp; 6] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_6) -> array<_Tp, 6> {
        __to_array_rvalue_impl_6::<_Tp>(__arr, p2)
    }
}

impl<_Tp: Copy> ToArrayRvalueImplArithmeticOverflow<_Tp> for *mut [_Tp; 2] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_2<usize>) -> array<_Tp, 2> {
        __to_array_rvalue_impl::<_Tp>(__arr, p2)
    }
}

impl<_Tp: Copy> ToArrayRvalueImplDisambiguation<_Tp> for *mut [_Tp; 4] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_4<usize>) -> array<_Tp, 4> {
        __to_array_rvalue_impl_4::<_Tp>(__arr, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut [u8; 5] as ToArrayRvalueImpl_2<u8>: __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_5<usize>) -> array<u8, 5> = crate::test_::unittests::copies::lib::array::__to_array_rvalue_impl_5);

#[cfg(feature = "v8")]
impl<T: Copy> ToArrayRvalueImplString<Local<T>> for *mut [Local<T>; 1] {
    #[inline(always)]
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_1) -> array<Local<T>, 1> {
        __to_array_rvalue_impl_1::<T>(__arr, p2)
    }
}

#[cfg(feature = "cctest")]
rt::forward!(*mut [Local<Value>; 3] as ToArrayRvalueImpl<Local<Value>>: __to_array_rvalue_impl(__arr: Self, p2: integer_sequence<usize>) -> array<Local<Value>, 3> = crate::test_::cctest::copies::lib::array::__to_array_rvalue_impl_3);

pub trait ToArrayRvalueImplString<_Tp>: Sized {
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_1) -> array<_Tp, 1>;
}

pub trait ToArrayRvalueImplArithmeticOverflow<_Tp>: Sized {
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_2<usize>) -> array<_Tp, 2>;
}

pub trait ToArrayRvalueImpl<_Tp>: Sized {
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence<usize>) -> array<_Tp, 3>;
}

pub trait ToArrayRvalueImplDisambiguation<_Tp>: Sized {
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_4<usize>) -> array<_Tp, 4>;
}

pub trait ToArrayRvalueImpl_2<_Tp>: Sized {
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_5<usize>) -> array<_Tp, 5>;
}

#[cfg(feature = "v8")]
pub trait ToArrayRvalueImplArchInstResource<_Tp>: Sized {
    unsafe fn __to_array_rvalue_impl(__arr: Self, p2: integer_sequence_6) -> array<_Tp, 6>;
}

#[inline]
pub unsafe fn to_array<_Tp: Copy, T: Copy>(__arr: T) -> array<_Tp, 1>
where
    T: ToArrayRvalueImplString<_Tp>,
{
    <T as ToArrayRvalueImplString<_Tp>>::__to_array_rvalue_impl(__arr, rt::zeroed!(integer_sequence_1))
}

#[inline]
pub unsafe fn to_array_2<_Tp: Copy, T: Copy>(__arr: T) -> array<_Tp, 2>
where
    T: ToArrayRvalueImplArithmeticOverflow<_Tp>,
{
    <T as ToArrayRvalueImplArithmeticOverflow<_Tp>>::__to_array_rvalue_impl(
        __arr,
        rt::zeroed!(integer_sequence_2<usize>),
    )
}

#[inline]
pub unsafe fn to_array_3<_Tp: Copy, T: Copy>(__arr: T) -> array<_Tp, 3>
where
    T: ToArrayRvalueImpl<_Tp>,
{
    <T as ToArrayRvalueImpl<_Tp>>::__to_array_rvalue_impl(__arr, rt::zeroed!(integer_sequence<usize>))
}

#[inline]
pub unsafe fn to_array_4<_Tp: Copy, T: Copy>(__arr: T) -> array<_Tp, 4>
where
    T: ToArrayRvalueImplDisambiguation<_Tp>,
{
    <T as ToArrayRvalueImplDisambiguation<_Tp>>::__to_array_rvalue_impl(__arr, rt::zeroed!(integer_sequence_4<usize>))
}

#[inline]
pub unsafe fn to_array_5<_Tp: Copy, T: Copy>(__arr: T) -> array<_Tp, 5>
where
    T: ToArrayRvalueImpl_2<_Tp>,
{
    <T as ToArrayRvalueImpl_2<_Tp>>::__to_array_rvalue_impl(__arr, rt::zeroed!(integer_sequence_5<usize>))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn to_array_6<_Tp: Copy, T: Copy>(__arr: T) -> array<_Tp, 6>
where
    T: ToArrayRvalueImplArchInstResource<_Tp>,
{
    <T as ToArrayRvalueImplArchInstResource<_Tp>>::__to_array_rvalue_impl(__arr, rt::zeroed!(integer_sequence_6))
}
