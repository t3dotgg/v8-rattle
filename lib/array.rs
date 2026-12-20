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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::equal::__Cr_equal_T_T_T_258_bc23d;
use crate::lib::__algorithm::fill_n::fill_n_T_usize_T_67;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::integer_sequence::{
    __Cr_integer_sequence_6d1a1, __Cr_integer_sequence_9525d, integer_sequence_usize_0,
};
use crate::lib::__utility::pair::pair;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{EphemeronKey, EphemeronValue};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::function_body_decoder_unittest::PublishTrackingInterface;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::TableOfRecentCompares_CompareEntry;
#[cfg(feature = "v8")]
use crate::include::cppgc::visitor::EphemeronPair;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::include::v8_primitive::String_;
#[cfg(feature = "v8")]
use crate::include::v8_unwinder::JSEntryStub;
#[cfg(feature = "v8")]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
use crate::lib::__utility::empty::__empty;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::tnode::TNode;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::ArchInstResource;
#[cfg(feature = "v8")]
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
#[cfg(feature = "v8")]
use crate::src::compiler::escape_analysis::Variable;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::persistent_map::PersistentMap_FocusedTree;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
#[cfg(feature = "v8")]
use crate::src::copies::lib::__utility::integer_sequence::integer_sequence_usize_0_1_2_3_4_5;
#[cfg(feature = "v8")]
use crate::src::handles::handles::DirectHandle;
#[cfg(feature = "v8")]
use crate::src::heap::mutable_page::MutablePage;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::ParallelMoveResolver_GapMoveTargets;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::wasm::decoder::Decoder_FullValidationTag;
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::{
    EmptyInterface, WasmFullDecoder, WasmFullDecoder_NoValidationTag_6328,
    WasmFullDecoder_NoValidationTag_LiftoffCompiler, WasmFullDecoder_NoValidationTag_cbac, WasmFullDecoder_a2bc,
};
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::StandardType;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::SmallZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_b7f31<_Tp, const _Size: usize> {
    pub __elems_: [_Tp; _Size],
}

#[cfg(feature = "v8")]
pub type __Cr_array_const_FocusedTree_ptr_32_30b83 =
    __Cr_array_b7f31<*const PersistentMap_FocusedTree<*mut Node, CsaLoadElimination_FieldInfo>, 32>;

#[cfg(feature = "v8")]
pub type __Cr_array_const_FocusedTree_ptr_32_f6107 =
    __Cr_array_b7f31<*const PersistentMap_FocusedTree<*mut Node, WasmLoadElimination_FieldOrElementValue>, 32>;

#[cfg(feature = "v8")]
pub type __Cr_array_const_FocusedTree_ptr_32_60ed0 =
    __Cr_array_b7f31<*const PersistentMap_FocusedTree<Variable, *mut Node>, 32>;

#[cfg(feature = "unittests")]
pub type array_100a = __Cr_array_b7f31<EphemeronPair<EphemeronKey, EphemeronValue>, 3>;

#[cfg(feature = "unittests")]
pub type array_CompareEntry_4096 = __Cr_array_b7f31<TableOfRecentCompares_CompareEntry<u8>, 4096>;

#[cfg(feature = "unittests")]
pub type array_CompareEntry_1024 = __Cr_array_b7f31<TableOfRecentCompares_CompareEntry<u32>, 1024>;

#[cfg(feature = "unittests")]
pub type array_CompareEntry_512 = __Cr_array_b7f31<TableOfRecentCompares_CompareEntry<usize>, 512>;

#[cfg(feature = "unittests")]
pub type array_CompareEntry_2048 = __Cr_array_b7f31<TableOfRecentCompares_CompareEntry<u16>, 2048>;

#[cfg(feature = "v8")]
pub type __Cr_array_fn_256_2fc14 =
    __Cr_array_b7f31<Option<unsafe fn(*mut WasmFullDecoder_a2bc, WasmOpcode) -> i32>, 256>;

#[cfg(feature = "v8")]
pub type __Cr_array_fn_256_f82b5 = __Cr_array_b7f31<
    Option<unsafe fn(*mut WasmFullDecoder<Decoder_FullValidationTag, EmptyInterface>, WasmOpcode) -> i32>,
    256,
>;

#[cfg(feature = "unittests")]
pub type __Cr_array_fn_256_99ded = __Cr_array_b7f31<
    Option<unsafe fn(*mut WasmFullDecoder<Decoder_FullValidationTag, PublishTrackingInterface>, WasmOpcode) -> i32>,
    256,
>;

#[cfg(feature = "v8")]
pub type __Cr_array_fn_256_ff8f9 =
    __Cr_array_b7f31<Option<unsafe fn(*mut WasmFullDecoder_NoValidationTag_6328, WasmOpcode) -> i32>, 256>;

#[cfg(feature = "v8")]
pub type __Cr_array_fn_256_f07c6 =
    __Cr_array_b7f31<Option<unsafe fn(*mut WasmFullDecoder_NoValidationTag_LiftoffCompiler, WasmOpcode) -> i32>, 256>;

#[cfg(feature = "v8")]
pub type __Cr_array_fn_256_f2437 =
    __Cr_array_b7f31<Option<unsafe fn(*mut WasmFullDecoder_NoValidationTag_cbac, WasmOpcode) -> i32>, 256>;

pub type array_array_bool_17_17 = __Cr_array_b7f31<__Cr_array_b7f31<bool, 17>, 17>;

pub type array_array_i8_16_100 = __Cr_array_b7f31<__Cr_array_b7f31<i8, 16>, 100>;

pub type array_array_u8_8_4 = __Cr_array_b7f31<__Cr_array_b7f31<u8, 8>, 4>;

#[cfg(feature = "v8")]
pub type array_array_StandardType_17_17 = __Cr_array_b7f31<__Cr_array_b7f31<StandardType, 17>, 17>;

pub type array_optional_Value_21 = __Cr_array_b7f31<__Cr_optional_15d95<u32>, 21>;

#[cfg(feature = "v8")]
pub type array_pair_Builtin_JSEntryStub_ptr_3 = __Cr_array_b7f31<pair<Builtin, *mut JSEntryStub>, 3>;

#[cfg(feature = "v8")]
pub type array_pair_MutablePage_ptr_usize_128 = __Cr_array_b7f31<pair<*mut MutablePage, usize>, 128>;

#[cfg(feature = "v8")]
pub type array_pair_ArchInstResource_i8_6 = __Cr_array_b7f31<pair<ArchInstResource, i8>, 6>;

pub type array_string_2 = __Cr_array_b7f31<basic_string<i8>, 2>;

impl<_Tp: Copy, const _Size: usize> rt::Destroy for __Cr_array_b7f31<_Tp, _Size>
where
    _Tp: rt::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_array_b7f31<_Tp, _Size>) { __Cr_array_b7f31::<_Tp, _Size>::dtor(this) }
}

impl<_Tp: Copy, const _Size: usize> __Cr_array_b7f31<_Tp, _Size> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self)
    where
        _Tp: rt::Destroy,
    {
        rt::destroy_array(&raw mut (*this).__elems_ as *mut _Tp, rt::len(&raw const (*this).__elems_));
    }

    /// No explicit construct/copy/destroy for aggregate type
    #[inline]
    pub unsafe fn fill(this: *mut Self, __u: *const _Tp) { fill_n_T_usize_T_67::<_Tp>(Self::data(this), _Size, __u); }

    /// iterators:
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut _Tp> { __wrap_iter::<*mut _Tp>::new_T(Self::data(this)) }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter<*const _Tp> {
        __wrap_iter::<*const _Tp>::new_T(Self::data_const(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut _Tp> {
        __wrap_iter::<*mut _Tp>::new_T(Self::data(this).add(_Size))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter<*const _Tp> {
        __wrap_iter::<*const _Tp>::new_T(Self::data_const(this).add(_Size))
    }

    /// capacity:
    #[inline]
    pub unsafe fn __Cr_size_const_4e757(this: *const Self) -> usize { _Size }

    #[inline]
    pub unsafe fn __Cr_size_const_2ee19(self) -> usize { _Size }

    /// element access:
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut _Tp {
        rt::check!(
            __n < _Size,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:276: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw mut (*this).__elems_ as *mut _Tp).add(__n)
    }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const _Tp {
        rt::check!(
            __n < _Size,
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"array:281: libc++ Hardening assertion __n < _Size failed: out-of-bounds access in std::array<T, N>\n"
                    .as_ptr()
            )
        );
        (&raw const (*this).__elems_ as *const _Tp).add(__n)
    }

    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut _Tp {
        if __n >= _Size {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw mut (*this).__elems_ as *mut _Tp).add(__n)
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut _Tp { &raw mut (*this).__elems_ as *mut _Tp }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const _Tp { &raw const (*this).__elems_ as *const _Tp }
}

pub type array_string_3 = __Cr_array_b7f31<basic_string<i8>, 3>;

pub type array_string_4 = __Cr_array_b7f31<basic_string<i8>, 4>;

pub type array_string_7 = __Cr_array_b7f31<basic_string<i8>, 7>;

pub type array_string_view_12 = __Cr_array_b7f31<basic_string_view<i8, char_traits_i8>, 12>;

pub type array_string_view_1 = __Cr_array_b7f31<basic_string_view<i8, char_traits_i8>, 1>;

pub type array_string_view_20 = __Cr_array_b7f31<basic_string_view<i8, char_traits_i8>, 20>;

pub type array_string_view_21 = __Cr_array_b7f31<basic_string_view<i8, char_traits_i8>, 21>;

pub type array_string_view_2 = __Cr_array_b7f31<basic_string_view<i8, char_traits_i8>, 2>;

pub type array_string_view_3 = __Cr_array_b7f31<basic_string_view<i8, char_traits_i8>, 3>;

pub type array_string_view_4 = __Cr_array_b7f31<basic_string_view<i8, char_traits_i8>, 4>;

pub type array_string_view_5 = __Cr_array_b7f31<basic_string_view<i8, char_traits_i8>, 5>;

pub type array_string_view_6 = __Cr_array_b7f31<basic_string_view<i8, char_traits_i8>, 6>;

pub type array_string_view_7 = __Cr_array_b7f31<basic_string_view<i8, char_traits_i8>, 7>;

pub type array_string_view_9 = __Cr_array_b7f31<basic_string_view<i8, char_traits_i8>, 9>;

#[cfg(feature = "cctest")]
pub type array_Global_Object_10 = __Cr_array_b7f31<Global<Object>, 10>;

#[cfg(feature = "v8")]
pub type array_Local_String__1 = __Cr_array_b7f31<Local<String_>, 1>;

#[cfg(feature = "cctest")]
pub type array_Local_Value_10 = __Cr_array_b7f31<Local<Value>, 10>;

#[cfg(feature = "v8")]
pub type array_Local_Value_1 = __Cr_array_b7f31<Local<Value>, 1>;

#[cfg(feature = "cctest")]
pub type array_Local_Value_2 = __Cr_array_b7f31<Local<Value>, 2>;

#[cfg(feature = "cctest")]
pub type array_Local_Value_3 = __Cr_array_b7f31<Local<Value>, 3>;

#[cfg(feature = "cctest")]
pub type array_Local_Value_4 = __Cr_array_b7f31<Local<Value>, 4>;

#[cfg(feature = "cctest")]
pub type array_Local_Value_6 = __Cr_array_b7f31<Local<Value>, 6>;

#[cfg(feature = "unittests")]
pub type array_DirectHandle_Map_7 = __Cr_array_b7f31<DirectHandle<Map>, 7>;

#[cfg(feature = "v8")]
pub type array_DirectHandle_Name_2 = __Cr_array_b7f31<DirectHandle<Name>, 2>;

#[cfg(feature = "v8")]
pub type array_DirectHandle_Name_3 = __Cr_array_b7f31<DirectHandle<Name>, 3>;

#[cfg(feature = "v8")]
pub type array_DirectHandle_Object_1 = __Cr_array_b7f31<DirectHandle<crate::src::objects::objects::Object>, 1>;

#[cfg(feature = "v8")]
pub type array_DirectHandle_Object_2 = __Cr_array_b7f31<DirectHandle<crate::src::objects::objects::Object>, 2>;

#[cfg(feature = "unittests")]
pub type array_DirectHandle_Object_3 = __Cr_array_b7f31<DirectHandle<crate::src::objects::objects::Object>, 3>;

#[cfg(feature = "unittests")]
pub type array_DirectHandle_Object_4 = __Cr_array_b7f31<DirectHandle<crate::src::objects::objects::Object>, 4>;

#[cfg(feature = "v8")]
pub type array_SmallZoneVector_MapRef_2_3 = __Cr_array_b7f31<SmallZoneVector<MapRef, 2>, 3>;

#[cfg(feature = "v8")]
pub type array_SmallZoneVector_MapRef_2_4 = __Cr_array_b7f31<SmallZoneVector<MapRef, 2>, 4>;

#[cfg(feature = "builtins")]
pub type array_TNode_Object_4 = __Cr_array_b7f31<TNode<crate::src::objects::objects::Object>, 4>;

#[cfg(feature = "unittests")]
pub type array_V_Word32_1 = __Cr_array_b7f31<V<WordWithBits<32>>, 1>;

#[cfg(feature = "unittests")]
pub type array_V_Word32_2 = __Cr_array_b7f31<V<WordWithBits<32>>, 2>;

#[cfg(feature = "v8")]
impl<const _Size: usize> __Cr_array_b7f31<V<WordWithBits<32>>, _Size> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_82b2b() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room::<[V<WordWithBits<32>>; _Size]>();
                rt::construct_array(&raw mut v_1 as *mut V<WordWithBits<32>>, rt::len(&raw const v_1), |e_2| {
                    *e_2 = V::<WordWithBits<32>>::new()
                });
                v_1
            },
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_new_3d269() -> Self {
        Self {
            __elems_: {
                rt::local!(v_1, [V<WordWithBits<32>>; _Size]);
                rt::construct_array(v_1 as *mut V<WordWithBits<32>>, rt::len(v_1), |e_2| {
                    *e_2 = V::<WordWithBits<32>>::new()
                });
                *v_1
            },
        }
    }
}

#[cfg(feature = "unittests")]
pub type array_V_Word32_3 = __Cr_array_b7f31<V<WordWithBits<32>>, 3>;

#[cfg(feature = "unittests")]
pub type array_V_Word32_4 = __Cr_array_b7f31<V<WordWithBits<32>>, 4>;

#[cfg(feature = "unittests")]
pub type array_V_Word32_5 = __Cr_array_b7f31<V<WordWithBits<32>>, 5>;

#[cfg(feature = "unittests")]
pub type array_V_Word32_6 = __Cr_array_b7f31<V<WordWithBits<32>>, 6>;

#[cfg(feature = "v8")]
pub type __Cr_array_GapMoveTargets_16_61236 = __Cr_array_b7f31<ParallelMoveResolver_GapMoveTargets<Register>, 16>;

#[cfg(feature = "v8")]
pub type __Cr_array_GapMoveTargets_16_2e1ba = __Cr_array_b7f31<ParallelMoveResolver_GapMoveTargets<XMMRegister>, 16>;

impl<const _Size: usize> __Cr_array_b7f31<i32, _Size> {
    #[inline]
    pub unsafe fn at_const(this: *const Self, __n: usize) -> *const i32 {
        if __n >= _Size {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"array::at".as_ptr());
        }
        (&raw const (*this).__elems_ as *const i32).add(__n)
    }
}

#[cfg(feature = "unittests")]
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct __Cr_array_389e5<_Tp, const N: usize> {
    pub __elems_: [__empty; N],
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_array_8103f<_Tp, const N: usize> {
    pub __elems_: [__empty; N],
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "v8")]
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct __Cr_array_92459<_Tp> {
    pub __elems_: [__empty; 8],
    pub _of: std::marker::PhantomData<_Tp>,
}

#[cfg(feature = "unittests")]
impl<_Tp: Copy, const N: usize> __Cr_array_389e5<_Tp, N> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut _Tp { std::ptr::null_mut::<_Tp>() }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_array_92459<_Tp> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut _Tp { std::ptr::null_mut::<_Tp>() }

    /// capacity:
    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy, const N: usize> __Cr_array_8103f<_Tp, N> {
    #[inline]
    pub unsafe fn data_const(self) -> *const _Tp { std::ptr::null::<_Tp>() }

    #[inline]
    pub unsafe fn size(self) -> usize { 0 }
}

#[cfg(feature = "v8")]
impl<_Tp: Copy> __Cr_array_8103f<_Tp, 1> {
    #[inline]
    pub unsafe fn begin_const(self) -> __wrap_iter<*const _Tp> { __wrap_iter::<*const _Tp>::new_T(self.data_const()) }

    #[inline]
    pub unsafe fn end_const(self) -> __wrap_iter<*const _Tp> { __wrap_iter::<*const _Tp>::new_T(self.data_const()) }

    #[inline]
    pub unsafe fn op_index_const(self, p1: usize) -> *const _Tp {
        __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"array:434: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr())
    }
}

#[inline]
pub unsafe fn op_eq<_Tp: Copy, const _Size: usize>(
    __x: *const __Cr_array_b7f31<_Tp, _Size>,
    __y: *const __Cr_array_b7f31<_Tp, _Size>,
) -> bool {
    __Cr_equal_T_T_T_258_bc23d::<_Tp>(
        __Cr_array_b7f31::<_Tp, _Size>::begin_const(__x),
        __Cr_array_b7f31::<_Tp, _Size>::end_const(__x),
        __Cr_array_b7f31::<_Tp, _Size>::begin_const(__y),
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get<const _Size: usize, const _Ip: usize>(__a: *mut __Cr_array_b7f31<Register, _Size>) -> *mut Register {
    &raw mut (*__a).__elems_[_Ip]
}

#[inline]
pub unsafe fn get_541<_Tp: Copy, const _Size: usize, const _Ip: usize>(
    __a: *const __Cr_array_b7f31<_Tp, _Size>,
) -> *const _Tp {
    &raw const (*__a).__elems_[_Ip]
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn get_548<const _Size: usize, const _Ip: usize>(
    __a: *mut __Cr_array_b7f31<Register, _Size>,
) -> *mut Register {
    &raw mut (*__a).__elems_[_Ip]
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __to_array_rvalue_impl_integer_sequence_usize_0_1_2_3_4_5<_Tp: Copy>(
    __arr: *mut [_Tp; 6],
    p2: integer_sequence_usize_0_1_2_3_4_5,
) -> __Cr_array_b7f31<_Tp, 6> {
    __Cr_array_b7f31::<_Tp, 6> {
        __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5]],
    }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_integer_sequence_usize_0_1<_Tp: Copy>(
    __arr: *mut [_Tp; 2],
    p2: __Cr_integer_sequence_9525d<usize>,
) -> __Cr_array_b7f31<_Tp, 2> {
    __Cr_array_b7f31::<_Tp, 2> { __elems_: [(*__arr)[0], (*__arr)[1]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_integer_sequence_usize_0_1_2_3<_Tp: Copy>(
    __arr: *mut [_Tp; 4],
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> __Cr_array_b7f31<_Tp, 4> {
    __Cr_array_b7f31::<_Tp, 4> { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3]] }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __to_array_rvalue_impl<T: Copy>(
    __arr: *mut [Local<T>; 1],
    p2: integer_sequence_usize_0,
) -> __Cr_array_b7f31<Local<T>, 1> {
    __Cr_array_b7f31::<Local<T>, 1> { __elems_: [(*__arr)[0]] }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_to_array_T_584_998ed<_Tp: Copy>(__arr: *mut [_Tp; 6]) -> __Cr_array_b7f31<_Tp, 6> {
    __to_array_rvalue_impl_integer_sequence_usize_0_1_2_3_4_5::<_Tp>(
        __arr,
        rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5),
    )
}

#[inline]
pub unsafe fn __Cr_to_array_T_584_b10eb<_Tp: Copy>(__arr: *mut [_Tp; 2]) -> __Cr_array_b7f31<_Tp, 2> {
    __to_array_rvalue_impl_integer_sequence_usize_0_1::<_Tp>(__arr, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn __Cr_to_array_T_584_5f021<_Tp: Copy>(__arr: *mut [_Tp; 4]) -> __Cr_array_b7f31<_Tp, 4> {
    __to_array_rvalue_impl_integer_sequence_usize_0_1_2_3::<_Tp>(__arr, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_to_array_T_584_52ebd<T: Copy>(__arr: *mut [Local<T>; 1]) -> __Cr_array_b7f31<Local<T>, 1> {
    __to_array_rvalue_impl::<T>(__arr, rt::zeroed!(integer_sequence_usize_0))
}
