// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphTest_ExportSnapshot;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::pointer_traits::__Cr___static_fancy_pointer_cast_T_245_164bf;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __tree_0a7e, __tree_0e98, __tree_2a69, __tree_36c3, __tree_5310, __tree_5370, __tree_5dee,
    __tree_6a1b, __tree_a712, __tree_a9f2, __tree_adff, __tree_b22f, __tree_b4ae, __tree_b5e7, __tree_b927,
    __tree_cd45, __tree_const_iterator_17de, __tree_const_iterator_6732, __tree_const_iterator_8b6e,
    __tree_const_iterator_ff28, __tree_dc5d, __tree_dd3b, __tree_e42e, __tree_ec7b, __tree_eda1,
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_f332, __tree_f4a3, __tree_f6fe, __tree_iterator_03f3,
    __tree_iterator_0c80, __tree_iterator_1821, __tree_iterator_33c5, __tree_iterator_42c5, __tree_iterator_5292,
    __tree_iterator_5447, __tree_iterator_5d76, __tree_iterator_730f, __tree_iterator_988f, __tree_iterator_a877,
    __tree_iterator_b2cb, __tree_iterator_e863, __tree_iterator_f4c3, __tree_node___value_type_Key_Key_void_ptr,
    __tree_node___value_type_i32_i32_void_ptr, __tree_node_base_void_ptr, __tree_node_c9a1,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_df36d, pair, pair_1a71, pair_21b3, pair_2a92, pair_391d, pair_4185, pair_6dad, pair_81b1, pair_9053,
    pair_a98b, pair_abeb, pair_b5d2, pair_c1c7, pair_const_ShuffleKey_6bb4, pair_const_i32_MoveOnlyType_i32,
    pair_const_i32_string, pair_const_string_CapturedOperation, pair_const_string_Value, pair_const_string_i32,
    pair_const_usize_MoveOnlyType_usize, pair_e2bc,
};
use crate::lib::__utility::piecewise_construct::{piecewise_construct, piecewise_construct_};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::{initializer_list, initializer_list_51ba, initializer_list_pair_const_i32_i32};
use crate::lib::map::{
    CompilationPriorities, JsonObject, ShuffleMap, __map_const_iterator, __map_iterator, __map_value_compare_031b,
    __map_value_compare_ShuffleKey_4be5, __map_value_compare_c6e9, __map_value_compare_i32_ae81,
    __map_value_compare_i32_pair_const_i32_i32_less_i32, __map_value_compare_string_f113, map_3020, map_40e3, map_7e33,
    map_Key_Key, map_MachineRepresentation_i32, map_ff67, map_i32_Constant, map_i32_MoveOnlyType_i32, map_i32_i32,
    map_i32_string, map_string_CanonicalTypeIndex, map_string_CapturedOperation, map_string_ExportSnapshot,
    map_string_Global_Module, map_string_Value, map_string_i32, map_string_unique_ptr_GcHistogram,
    map_string_unique_ptr_vector_i32, map_u32_i32, map_usize_MoveOnlyType_usize, map_usize_bool,
    multimap_CrashKeyId_string, multimap_c7b2,
};
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::opaque::__value_type_9c3c;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{SourceTextModuleDescriptor_AstRawStringComparer, SourceTextModuleDescriptor_Entry};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::backend::instruction::{Constant, InstructionOperand};
use crate::src::parsing::scanner::Scanner_Location;
use crate::src::torque::ls::json::JsonValue;
use crate::src::wasm::wasm_module::CompilationPriority;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CapturedOperation;
use crate::test_::unittests::copies::lib::__algorithm::equal::{equal_7254, equal_ad48};
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;

impl __map_value_compare_i32_ae81 {
    #[inline]
    pub unsafe fn call_pair_const_CrashKeyId_string_ref(
        self,
        __x: *const pair_const_i32_string,
        __y: *const pair_const_i32_string,
    ) -> bool {
        __Cr_less_755af::<i32> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_T_T_const_07e87((*__x).first, (*__y).first)
    }
}

impl __map_value_compare_c6e9 {
    #[inline]
    pub unsafe fn call_pair_const_AstRawString_ptr_Entry_ptr_ref_AstRa(
        this: *const Self,
        __x: pair<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>,
        __y: *const AstRawString,
    ) -> bool {
        SourceTextModuleDescriptor_AstRawStringComparer::call(
            this as *const SourceTextModuleDescriptor_AstRawStringComparer,
            __x.first,
            __y,
        )
    }

    #[inline]
    pub unsafe fn call_AstRawString_ptr_ref(
        this: *const Self,
        __x: *const AstRawString,
        __y: pair<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>,
    ) -> bool {
        SourceTextModuleDescriptor_AstRawStringComparer::call(
            this as *const SourceTextModuleDescriptor_AstRawStringComparer,
            __x,
            __y.first,
        )
    }
}

impl __map_value_compare_i32_pair_const_i32_i32_less_i32 {
    #[inline]
    pub unsafe fn call_pair_const_i32_i32_ref(self, __x: pair<i32, i32>, __y: i32) -> bool {
        __Cr_less_755af::<i32> { _empty: 0, _of: std::marker::PhantomData }.__Cr_call_T_T_const_07e87(__x.first, __y)
    }
}

impl __map_value_compare_string_f113 {
    #[inline]
    pub unsafe fn call_pair_const_string_Value_ref(
        self,
        __x: *const pair_const_string_Value,
        __y: *const basic_string<i8>,
    ) -> bool {
        __Cr_less_755af::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_string_ref_string_ref_const_a9e2f(&raw const (*__x).first, __y)
    }

    #[inline]
    pub unsafe fn call_string_ref(self, __x: *const basic_string<i8>, __y: *const pair_const_string_Value) -> bool {
        __Cr_less_755af::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_string_ref_string_ref_const_a9e2f(__x, &raw const (*__y).first)
    }
}

impl __map_value_compare_031b {
    #[inline]
    pub unsafe fn call_pair_const_MachineRepresentation_i32_ref(
        self,
        __x: pair<u8, i32>,
        __y: MachineRepresentation,
    ) -> bool {
        __Cr_less_755af::<u8> { _empty: 0, _of: std::marker::PhantomData }.__Cr_call_T_T_const_8442f(__x.first, __y)
    }
}

impl __map_value_compare_ShuffleKey_4be5 {
    #[inline]
    pub unsafe fn call_pair_const_ShuffleKey_6bb4_ref(
        self,
        __x: *const pair_const_ShuffleKey_6bb4,
        __y: ShuffleKey,
    ) -> bool {
        __Cr_less_755af::<u32> { _empty: 0, _of: std::marker::PhantomData }.call_ShuffleKey_ref((*__x).first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_CZString_Value {
    pub __tree_: __tree_5370,
}

impl rt::Destroy for map_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_i32_i32) { map_i32_i32::__Cr_dtor_d26fd(this) }
}

impl rt::Destroy for map_string_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_Value) { map_string_Value::__Cr_dtor_69acd(this) }
}

impl rt::Destroy for map_string_unique_ptr_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_unique_ptr_vector_i32) {
        map_string_unique_ptr_vector_i32::__Cr_dtor_2f331(this)
    }
}

impl rt::Destroy for map_string_unique_ptr_GcHistogram {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_unique_ptr_GcHistogram) {
        map_string_unique_ptr_GcHistogram::__Cr_dtor_e0f8f(this)
    }
}

impl rt::Destroy for map_string_CanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_string_CanonicalTypeIndex) { map_string_CanonicalTypeIndex::__Cr_dtor_10063(this) }
}

impl rt::Destroy for map_usize_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_usize_bool) { map_usize_bool::__Cr_dtor_d75ed(this) }
}

impl rt::Destroy for map_MachineRepresentation_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_MachineRepresentation_i32) { map_MachineRepresentation_i32::__Cr_dtor_d26fd(this) }
}

impl rt::Destroy for map_3020 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_3020) { map_3020::__Cr_dtor_d75ed(this) }
}

impl rt::Destroy for ShuffleMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut ShuffleMap) { ShuffleMap::__Cr_dtor_d26fd(this) }
}

impl map_Key_Key {
    #[inline]
    pub unsafe fn ctor_map_Key_Key_ref(this: *mut Self, __m: *const Self) {
        __tree_2a69::ctor___tree_2a69_ref(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }

    #[inline]
    pub unsafe fn __Cr_erase_Key_ref_9f04c(this: *mut Self, __k: *const InterpreterState_Key) -> usize {
        __tree_2a69::__Cr___erase_unique_Key_Key_ref_2222_2d59f(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn find_Key_ref_const(
        this: *const Self,
        __k: *const InterpreterState_Key,
    ) -> __map_const_iterator<__tree_const_iterator_17de> {
        __map_const_iterator::<__tree_const_iterator_17de>::__Cr_new_T_dfe2f(__tree_2a69::find_Key_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }

    pub unsafe fn op_index_Key_ref(this: *mut Self, __k: *mut InterpreterState_Key) -> *mut InterpreterState_Key {
        &raw mut (*__tree_iterator_42c5::__Cr_op_arrow_const_c6c03(
            &__tree_2a69::__emplace_unique_a716(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut InterpreterState_Key>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn ctor_initializer_list_pair_const_i32_i32(
        this: *mut Self,
        __il: initializer_list_pair_const_i32_i32,
        __comp: __Cr_less_755af<i32>,
    ) {
        __tree_b4ae::__Cr_ctor_T_fc3e7(
            &raw mut (*this).__tree_,
            __map_value_compare_i32_pair_const_i32_i32_less_i32::new_T(__comp),
        );
        Self::insert_const_pair_const_i32_i32_ptr(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn emplace_i32_ref_i32_ref(this: *mut Self, __args: *const i32, __args_2: *const i32) -> pair_b5d2 {
        pair_b5d2::__Cr_new_T_185_7f1c3(__tree_b4ae::__emplace_unique_i32_ref_i32_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_i32_ref_i32(this: *mut Self, __args: *mut i32, __args_2: *mut i32) -> pair_b5d2 {
        pair_b5d2::__Cr_new_T_185_7f1c3(__tree_b4ae::__emplace_unique_i32_ref_i32(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn insert_pair_const_i32_i32_ref(this: *mut Self, __v: *mut pair<i32, i32>) -> pair_b5d2 {
        pair_b5d2::__Cr_new_T_185_7f1c3(__tree_b4ae::__emplace_unique_pair_const_i32_i32(&raw mut (*this).__tree_, __v))
    }

    #[inline]
    pub unsafe fn insert_const_pair_const_i32_i32_ptr(
        this: *mut Self,
        __first: *const pair<i32, i32>,
        __last: *const pair<i32, i32>,
    ) {
        __tree_b4ae::__insert_range_unique_fe8b(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn try_emplace_i32_ref(this: *mut Self, __k: *const i32, __args: *mut i32) -> pair_b5d2 {
        pair_b5d2::__Cr_new_T_185_7f1c3(__tree_b4ae::__emplace_unique_8a04(
            &raw mut (*this).__tree_,
            piecewise_construct,
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*mut i32>(__args),
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_i32_ref_1251(this: *mut Self, __k: *mut i32, __args: *const i32) -> pair_b5d2 {
        pair_b5d2::__Cr_new_T_185_7f1c3(__tree_b4ae::__emplace_unique_1cb6(
            &raw mut (*this).__tree_,
            piecewise_construct,
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__args),
        ))
    }

    #[inline]
    pub unsafe fn __Cr_erase_i32_ref_163d3(this: *mut Self, __k: *const i32) -> usize {
        __tree_b4ae::__Cr___erase_unique_i32_i32_ref_2222_04047(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const i32) -> usize {
        __tree_b4ae::__Cr___count_unique_i32_i32_ref_const_2244_e95d2(&raw const (*this).__tree_, __k)
    }

    pub unsafe fn __Cr_op_index_i32_ref_5e3bc(this: *mut Self, __k: *const i32) -> *mut i32 {
        &raw mut (*__tree_iterator_730f::__Cr_op_arrow_const_c6c03(
            &__tree_b4ae::__emplace_unique_1a62(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_MachineRepresentation_i32 {
    #[inline]
    pub unsafe fn ctor_initializer_list_51ba(
        this: *mut Self,
        __il: initializer_list_51ba,
        __comp: __Cr_less_755af<u8>,
    ) {
        __tree_5dee::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __map_value_compare_031b::new_T(__comp));
        Self::insert_e7c6(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn emplace_MachineRepresentation_i32_ref(
        this: *mut Self,
        __args: *mut MachineRepresentation,
        __args_2: *const i32,
    ) -> pair_2a92 {
        pair_2a92::__Cr_new_T_185_7f1c3(__tree_5dee::__emplace_unique_MachineRepresentation_i32_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn insert_e7c6(this: *mut Self, __first: *const pair<u8, i32>, __last: *const pair<u8, i32>) {
        __tree_5dee::__insert_range_unique_3453(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn __Cr_find_MachineRepresentation_ref_51da1(
        this: *mut Self,
        __k: *const MachineRepresentation,
    ) -> __map_iterator<__tree_iterator_a877> {
        __map_iterator::<__tree_iterator_a877>::new_T(__tree_5dee::find_MachineRepresentation(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl ShuffleMap {
    #[inline]
    pub unsafe fn ctor_initializer_list_ae3b(
        this: *mut Self,
        __il: initializer_list<pair_const_ShuffleKey_6bb4>,
        __comp: __Cr_less_755af<u32>,
    ) {
        __tree_b22f::__Cr_ctor_T_fc3e7(&raw mut (*this).__tree_, __map_value_compare_ShuffleKey_4be5::new_T(__comp));
        Self::insert_9a30(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_9a30(
        this: *mut Self,
        __first: *const pair_const_ShuffleKey_6bb4,
        __last: *const pair_const_ShuffleKey_6bb4,
    ) {
        __tree_b22f::__insert_range_unique_8460(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn find_ShuffleKey_ref(this: *mut Self, __k: *const ShuffleKey) -> __map_iterator<__tree_iterator_33c5> {
        __map_iterator::<__tree_iterator_33c5>::new_T(__tree_b22f::find_ShuffleKey(&raw mut (*this).__tree_, __k))
    }

    pub unsafe fn op_index_ShuffleKey_ref(this: *mut Self, __k: *mut ShuffleKey) -> *const __Cr_array_b7f31<i8, 16> {
        &raw const (*__tree_iterator_33c5::__Cr_op_arrow_const_c6c03(
            &__tree_b22f::__emplace_unique_3ea4(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut ShuffleKey>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_Value {
    #[inline]
    pub unsafe fn __Cr_dtor_69acd(this: *mut Self) { __tree_adff::__Cr_dtor_03bb6(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert_pair_string_Value_0(this: *mut Self, __p: *mut pair_const_string_Value) -> pair_9053 {
        pair_9053::__Cr_new_T_185_7f1c3(__tree_adff::__emplace_unique_pair_string_Value(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn insert_pair_string_Value_0___map_const_iterator_7e62(
        this: *mut Self,
        __pos: __map_const_iterator<__tree_const_iterator_6732>,
        __p: *mut pair_const_string_Value,
    ) -> __map_iterator<__tree_iterator_5292> {
        __map_iterator::<__tree_iterator_5292>::new_T(
            __tree_adff::__emplace_hint_unique_pair_string_Value(&raw mut (*this).__tree_, __pos.__i_, __p).first,
        )
    }
}

impl map_string_unique_ptr_vector_i32 {
    #[inline]
    pub unsafe fn __Cr_dtor_2f331(this: *mut Self) { __tree_a712::__Cr_dtor_2fe79(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn __Cr_clear_6cead(this: *mut Self) { __tree_a712::__Cr_clear_1e33f(&raw mut (*this).__tree_); }
}

impl map_string_unique_ptr_GcHistogram {
    #[inline]
    pub unsafe fn __Cr_dtor_e0f8f(this: *mut Self) { __tree_f332::__Cr_dtor_8e035(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn __Cr_clear_b7e86(this: *mut Self) { __tree_f332::__Cr_clear_062ba(&raw mut (*this).__tree_); }
}

impl map_string_Global_Module {
    #[inline]
    pub unsafe fn __Cr_dtor_462d2(this: *mut Self) { __tree_0e98::__Cr_dtor_cfbee(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn emplace_string_ref_Global_Module(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut Global<Module>,
    ) -> pair_6dad {
        pair_6dad::__Cr_new_T_185_7f1c3(__tree_0e98::__emplace_unique_string_ref_Global_Module(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_clear_ffd09(this: *mut Self) { __tree_0e98::__Cr_clear_f30b1(&raw mut (*this).__tree_); }
}

impl map_string_CapturedOperation {
    #[inline]
    pub unsafe fn __Cr_dtor_17fd1(this: *mut Self) { __tree_e42e::__Cr_dtor_d55d4(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert_pair_const_string_CapturedOperation_ref(
        this: *mut Self,
        __v: *mut pair_const_string_CapturedOperation,
    ) -> pair_abeb {
        pair_abeb::__Cr_new_T_185_7f1c3(__tree_e42e::__emplace_unique_b86e(&raw mut (*this).__tree_, __v))
    }

    pub unsafe fn __Cr_op_index_string_ref_35ed6(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> *mut TestInstance_CapturedOperation {
        &raw mut (*__tree_iterator_03f3::__Cr_op_arrow_const_e5f95(
            &__tree_e42e::__emplace_unique_7945(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_ExportSnapshot {
    #[inline]
    pub unsafe fn emplace_string_ref_ExportSnapshot(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *mut ModuleGraphTest_ExportSnapshot,
    ) -> pair_1a71 {
        pair_1a71::__Cr_new_T_185_7f1c3(__tree_f6fe::__emplace_unique_string_ref_ExportSnapshot(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn emplace_fb9c(this: *mut Self, __args: *mut pair_const_usize_MoveOnlyType_usize) -> pair_391d {
        pair_391d::__Cr_new_T_185_7f1c3(__tree_36c3::__emplace_unique_e714(&raw mut (*this).__tree_, __args))
    }

    #[inline]
    pub unsafe fn emplace_usize_ref_MoveOnlyType_usize(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut MoveOnlyType<usize>,
    ) -> pair_391d {
        pair_391d::__Cr_new_T_185_7f1c3(__tree_36c3::__emplace_unique_usize_ref_MoveOnlyType_usize(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn insert_pair_const_usize_MoveOnlyType_usize_ref(
        this: *mut Self,
        __v: *mut pair_const_usize_MoveOnlyType_usize,
    ) -> pair_391d {
        pair_391d::__Cr_new_T_185_7f1c3(__tree_36c3::__emplace_unique_e714(&raw mut (*this).__tree_, __v))
    }
}

impl map_i32_Constant {
    #[inline]
    pub unsafe fn insert_pair_i32_Constant_0(this: *mut Self, __p: *mut pair<i32, Constant>) -> pair_21b3 {
        pair_21b3::__Cr_new_T_185_7f1c3(__tree_ec7b::__emplace_unique_pair_i32_Constant(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn __Cr_find_i32_ref_const_6d0b8(
        this: *const Self,
        __k: *const i32,
    ) -> __map_const_iterator<__tree_const_iterator_8b6e> {
        __map_const_iterator::<__tree_const_iterator_8b6e>::__Cr_new_T_dfe2f(
            __tree_ec7b::__Cr_find_i32_i32_ref_const_1267_1356f(&raw const (*this).__tree_, __k),
        )
    }
}

impl map_3020 {
    #[inline]
    pub unsafe fn insert_e142(this: *mut Self, __p: *mut pair<InstructionOperand, u8>) -> pair_81b1 {
        pair_81b1::__Cr_new_T_185_7f1c3(__tree_eda1::__emplace_unique_963e(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn find_InstructionOperand_ref(
        this: *mut Self,
        __k: *const InstructionOperand,
    ) -> __map_iterator<__tree_iterator_b2cb> {
        __map_iterator::<__tree_iterator_b2cb>::new_T(
            __tree_eda1::__Cr_find_InstructionOperand_InstructionOperand_ref_1259_1f4dc(&raw mut (*this).__tree_, __k),
        )
    }
}

impl map_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn insert_pair_const_i32_MoveOnlyType_i32_ref(
        this: *mut Self,
        __v: *mut pair_const_i32_MoveOnlyType_i32,
    ) -> pair_4185 {
        pair_4185::__Cr_new_T_185_7f1c3(__tree_0a7e::__emplace_unique_pair_const_i32_MoveOnlyType_i32(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    pub unsafe fn __Cr_op_index_i32_ref_743cf(this: *mut Self, __k: *const i32) -> *mut MoveOnlyType<i32> {
        &raw mut (*__tree_iterator_5447::__Cr_op_arrow_const_c6c03(
            &__tree_0a7e::__emplace_unique_a656(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_i32 {
    #[inline]
    pub unsafe fn insert_pair_const_string_i32_ref(this: *mut Self, __v: *mut pair_const_string_i32) -> pair_a98b {
        pair_a98b::__Cr_new_T_185_7f1c3(__tree_dd3b::__emplace_unique_pair_const_string_i32(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    pub unsafe fn __Cr_op_index_string_ref_21aa9(this: *mut Self, __k: *mut basic_string<i8>) -> *mut i32 {
        &raw mut (*__tree_iterator_988f::__Cr_op_arrow_const_e5f95(
            &__tree_dd3b::__emplace_unique_2381(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_7e33 {
    #[inline]
    pub unsafe fn find_AstRawString_ptr_ref_const(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> __map_const_iterator<__tree_const_iterator_ff28> {
        __map_const_iterator::<__tree_const_iterator_ff28>::__Cr_new_T_dfe2f(__tree_b5e7::find_const_AstRawString_ptr(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl JsonObject {
    #[inline]
    pub unsafe fn __Cr_count_string_ref_const_32456(this: *const Self, __k: *const basic_string<i8>) -> usize {
        __tree_5310::__Cr___count_unique_string_string_ref_const_2244_a4356(&raw const (*this).__tree_, __k)
    }

    pub unsafe fn __Cr_op_index_string_ref_47bde(this: *mut Self, __k: *mut basic_string<i8>) -> *mut JsonValue {
        &raw mut (*__tree_iterator_1821::__Cr_op_arrow_const_e5f95(
            &__tree_5310::__emplace_unique_e345(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_string {
    pub unsafe fn __Cr_op_index_i32_ref_4b6b4(this: *mut Self, __k: *const i32) -> *mut basic_string<i8> {
        &raw mut (*__tree_iterator_f4c3::__Cr_op_arrow_const_e5f95(
            &__tree_b927::__emplace_unique_d65e(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn __Cr_op_index_i32_ref_82633(this: *mut Self, __k: *mut i32) -> *mut basic_string<i8> {
        &raw mut (*__tree_iterator_f4c3::__Cr_op_arrow_const_e5f95(
            &__tree_b927::__emplace_unique_0cba(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_usize_bool {
    pub unsafe fn __Cr_op_index_usize_ref_a52ea(this: *mut Self, __k: *const usize) -> *mut bool {
        &raw mut (*__tree_iterator_5d76::__Cr_op_arrow_const_e5f95(
            &__tree_cd45::__emplace_unique_7b15(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const usize>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn __Cr_op_index_usize_ref_06b8a(this: *mut Self, __k: *mut usize) -> *mut bool {
        &raw mut (*__tree_iterator_5d76::__Cr_op_arrow_const_e5f95(
            &__tree_cd45::__emplace_unique_09e0(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut usize>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_i32 {
    pub unsafe fn op_index_UseCounterFeature_ref(this: *mut Self, __k: *const Isolate_UseCounterFeature) -> *mut i32 {
        &raw mut (*__tree_iterator_0c80::__Cr_op_arrow_const_c6c03(
            &__tree_f4a3::__emplace_unique_49ca(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const Isolate_UseCounterFeature>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl CompilationPriorities {
    pub unsafe fn __Cr_op_index_u32_ref_94997(this: *mut Self, __k: *mut u32) -> *mut CompilationPriority {
        &raw mut (*__tree_iterator_e863::__Cr_op_arrow_const_c6c03(
            &__tree_dc5d::__emplace_unique_fca6(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut u32>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_40e3 {
    pub unsafe fn __Cr_at_AstRawString_ptr_ref_const_40a88(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> *const *const SourceTextModuleDescriptor_Entry {
        let mut parts = __tree_a9f2::__find_equal_AstRawString_ptr_ref_const_1437(&raw const (*this).__tree_, __k);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node_c9a1::__get_value(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_c9a1,
        >(*child)))
        .second
    }
}

impl map_ff67 {
    pub unsafe fn __Cr_at_AstRawString_ptr_ref_const_ffdac(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> *const pair<*const AstRawString, Scanner_Location> {
        let mut parts = __tree_6a1b::__find_equal_const_AstRawString_ptr_const(&raw const (*this).__tree_, __k);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__Cr___tree_node_c55ed::<__value_type_9c3c, pair_e2bc>::__get_value(
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __Cr___tree_node_c55ed<__value_type_9c3c, pair_e2bc>,
            >(*child),
        ))
        .second
    }
}

#[inline]
pub unsafe fn op_eq_i32_i32_less_i32_721c(__x: *const map_i32_i32, __y: *const map_i32_i32) -> bool {
    map_i32_i32::size(__x) == map_i32_i32::size(__y)
        && equal_7254(
            map_i32_i32::begin_const::<__tree_node___value_type_i32_i32_void_ptr>(__x),
            map_i32_i32::end_const::<__tree_node___value_type_i32_i32_void_ptr>(__x),
            map_i32_i32::begin_const::<__tree_node___value_type_i32_i32_void_ptr>(__y),
        )
}

#[inline]
pub unsafe fn op_eq_Key_Key_less_Key_cd27(__x: *const map_Key_Key, __y: *const map_Key_Key) -> bool {
    map_Key_Key::size(__x) == map_Key_Key::size(__y)
        && equal_ad48(
            map_Key_Key::begin_const::<__tree_node___value_type_Key_Key_void_ptr>(__x),
            map_Key_Key::end_const::<__tree_node___value_type_Key_Key_void_ptr>(__x),
            map_Key_Key::begin_const::<__tree_node___value_type_Key_Key_void_ptr>(__y),
        )
}

impl rt::Destroy for multimap_CrashKeyId_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut multimap_CrashKeyId_string) { multimap_CrashKeyId_string::__Cr_dtor_7782c(this) }
}

impl multimap_CrashKeyId_string {
    #[inline]
    pub unsafe fn __Cr_dtor_7782c(this: *mut Self) { __tree_b927::__Cr_dtor_f1c91(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut pair_const_i32_string) -> __map_iterator<__tree_iterator_f4c3> {
        __map_iterator::<__tree_iterator_f4c3>::new_T(__tree_b927::__emplace_multi_pair_const_CrashKeyId_string(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_clear_a7d5e(this: *mut Self) { __tree_b927::__Cr_clear_28d6d(&raw mut (*this).__tree_); }
}

impl multimap_c7b2 {
    #[inline]
    pub unsafe fn find_AstRawString_ptr_ref(
        this: *const Self,
        __k: *const *const AstRawString,
    ) -> __map_const_iterator<__tree_const_iterator_ff28> {
        __map_const_iterator::<__tree_const_iterator_ff28>::__Cr_new_T_dfe2f(__tree_b5e7::find_const_AstRawString_ptr(
            &raw const (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *const AstRawString) -> usize {
        __tree_b5e7::__count_multi_const_AstRawString_ptr(&raw const (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn equal_range_AstRawString_ptr_ref(this: *const Self, __k: *const *const AstRawString) -> pair_c1c7 {
        pair_c1c7::new_13c1(__tree_b5e7::__equal_range_multi_const_AstRawString_ptr(&raw const (*this).__tree_, __k))
    }
}
