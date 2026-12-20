//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::imports::{Json_ctor_Value_ref_6eaf1, Json_ctor_Value_ref_e9d08};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, strong_ordering,
};
use crate::lib::__compare::synth_three_way::{Lambda, __synth_three_way_};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_BoundedPageAllocator, unique_ptr_Entry, unique_ptr_GcHistogram,
    unique_ptr_MaglevCompilationInfo, unique_ptr_MoveOnlyAny, unique_ptr_TestObject, unique_ptr_vector_i32,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::__tree_const_iterator_ff28;
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{
    pair, pair_158c, pair_3bd7, pair_Handle_String__f3fb, pair_Local_Promise_45d0, pair_c1c7,
    pair_const_i32_MoveOnlyType_i32, pair_const_i32_string, pair_const_i8_ptr_Handle_Smi, pair_const_string_5cdf,
    pair_const_string_9b1d, pair_const_string_CachedKey, pair_const_string_CanonicalTypeIndex,
    pair_const_string_CapturedOperation, pair_const_string_Global_Module, pair_const_string_JsonValue,
    pair_const_string_Value, pair_const_string_bool, pair_const_string_f1fd, pair_const_string_unique_ptr_Entry,
    pair_const_usize_MoveOnlyType_usize, pair_const_usize_string, pair_span_const_u8_9d38, pair_string_ByteSize,
    pair_string_Handle_Object, pair_string_Handle_Smi, pair_string_Regexp_ptr, pair_string_view_string_view,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_i32, vector_i8};
use crate::lib::json::value::Value;
use crate::lib::map::__map_const_iterator;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::lib::variant::variant_37e9;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::small_map::SmallMap_a279_iterator;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::inspector::string_16::String16;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_kna_map::{KnaMap_i32_i32_4, KnaMap_i32_i32_4_Pool};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::LineAndColumn;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::value_type::{IndependentValueType, ValueType};
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CapturedOperation;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher_string;
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{MockAvailableExpression, MockNodeInfo};
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;

impl pair_const_string_9b1d {
    #[inline]
    pub unsafe fn __Cr_dtor_03cdb(this: *mut Self) {
        unique_ptr_vector_i32::__Cr_dtor_deea1(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }
}

impl pair_const_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn __Cr_dtor_5109c(this: *mut Self) {
        unique_ptr_Entry::__Cr_dtor_795da(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_i8_ptr_ref_mutrtcvoid_0(this: *mut Self, __u1: *const i8, __u2: *mut *mut rt::c_void) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, __u1, rt::zeroed!(allocator<i8>));
        (*this).second = unique_ptr_Entry::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
}

impl pair_const_string_5cdf {
    #[inline]
    pub unsafe fn __Cr_dtor_61ead(this: *mut Self) {
        unique_ptr_GcHistogram::__Cr_dtor_25c71(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }
}

impl pair_const_string_Global_Module {
    #[inline]
    pub unsafe fn __Cr_dtor_624c8(this: *mut Self) {
        Global::<Module>::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_string_ref_Global_Module_0(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *mut Global<Module>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        Global::<Module>::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_const_string_CapturedOperation {
    #[inline]
    pub unsafe fn __Cr_dtor_7b4a2(this: *mut Self) {
        TestInstance_CapturedOperation::dtor(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_pair_const_string_CapturedOperation_ref(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        TestInstance_CapturedOperation::ctor_CapturedOperation_ref(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_string_ref_CapturedOperation_0(
        this: *mut Self,
        __u1: *const basic_string<i8>,
        __u2: *mut TestInstance_CapturedOperation,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        TestInstance_CapturedOperation::ctor_CapturedOperation_ref(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_fb2fe(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_ef036(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_ef036(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        (*this).second = rt::zeroed!(TestInstance_CapturedOperation);
        TestInstance_CapturedOperation::ctor(&raw mut (*this).second);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_12d1 {
    pub first: *const variant_37e9,
    pub second: *const variant_37e9,
}

impl rt::Destroy for pair_const_usize_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_usize_string) { pair_const_usize_string::__Cr_dtor_8fd1f(this) }
}

impl rt::Destroy for pair_const_i32_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_i32_string) { pair_const_i32_string::__Cr_dtor_8fd1f(this) }
}

impl pair<i32, KnaMap_i32_i32_4> {
    #[inline]
    pub unsafe fn __Cr_dtor_0c6e9(this: *mut Self) { KnaMap_i32_i32_4::dtor(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn __Cr_new_pair_i32_KnaMap_i32_i32_4_ref_fcef8(p1: *const Self) -> Self {
        Self { first: (*p1).first, second: KnaMap_i32_i32_4::new(&raw const (*p1).second) }
    }

    #[inline]
    pub unsafe fn __Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(p1: *mut Self) -> Self {
        Self { first: (*p1).first, second: KnaMap_i32_i32_4::new_KnaMap_i32_i32_4_ref(&raw mut (*p1).second) }
    }

    #[inline]
    pub unsafe fn new_i32_ref_Pool_ptr_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const i32>,
        mut __second_args: __Cr_tuple_39ed7<*mut *mut KnaMap_i32_i32_4_Pool>,
    ) -> Self {
        Self::new_i32_ref_Pool_ptr_ref_0_0(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }

    #[inline]
    pub unsafe fn op_assign_pair_i32_KnaMap_i32_i32_4_ref(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        KnaMap_i32_i32_4::maglev_op_assign_T_000fd(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }

    #[inline]
    pub unsafe fn new_i32_ref_Pool_ptr_ref_0_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const i32>,
        __second_args: *mut __Cr_tuple_39ed7<*mut *mut KnaMap_i32_i32_4_Pool>,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const i32>(__first_args),
            second: KnaMap_i32_i32_4::new_Pool_ptr(*__Cr_get_T_1086_dd313::<*mut *mut KnaMap_i32_i32_4_Pool>(
                __second_args,
            )),
        }
    }
}

impl rt::Destroy for pair_span_const_u8_9d38 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_span_const_u8_9d38) { pair_span_const_u8_9d38::__Cr_dtor_b1478(this) }
}

impl pair_span_const_u8_9d38 {
    #[inline]
    pub unsafe fn __Cr_dtor_b1478(this: *mut Self) { unique_ptr_TestObject::__Cr_dtor_d7727(&raw mut (*this).second); }
}

impl rt::Destroy for pair_const_string_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_Value) { pair_const_string_Value::__Cr_dtor_5a50b(this) }
}

impl rt::Destroy for pair_string_Regexp_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_Regexp_ptr) { pair_string_Regexp_ptr::__Cr_dtor_aa801(this) }
}

impl rt::Destroy for pair_string_ByteSize {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_ByteSize) { pair_string_ByteSize::__Cr_dtor_aa801(this) }
}

impl rt::Destroy for pair_string_Handle_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_Handle_Object) { pair_string_Handle_Object::__Cr_dtor_aa801(this) }
}

impl rt::Destroy for pair_string_Handle_Smi {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_Handle_Smi) { pair_string_Handle_Smi::__Cr_dtor_aa801(this) }
}

impl rt::Destroy for pair_const_string_CanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_CanonicalTypeIndex) {
        pair_const_string_CanonicalTypeIndex::__Cr_dtor_aa801(this)
    }
}

impl pair<__Cr_unique_ptr_Task_abff1, TimeTicks> {
    #[inline]
    pub unsafe fn __Cr_dtor_6dbcb(this: *mut Self) {
        __Cr_unique_ptr_Task_abff1::__Cr_dtor_82e25(&raw mut (*this).first);
    }
}

impl rt::Destroy for pair<unique_ptr_MaglevCompilationInfo, *mut Graph> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<unique_ptr_MaglevCompilationInfo, *mut Graph>) {
        pair::<unique_ptr_MaglevCompilationInfo, *mut Graph>::__Cr_dtor_9eb9f(this)
    }
}

impl pair<unique_ptr_MaglevCompilationInfo, *mut Graph> {
    #[inline]
    pub unsafe fn __Cr_dtor_9eb9f(this: *mut Self) {
        unique_ptr_MaglevCompilationInfo::__Cr_dtor_8f934(&raw mut (*this).first);
    }
}

impl rt::Destroy for pair<vector_i32, vector_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<vector_i32, vector_i32>) { pair::<vector_i32, vector_i32>::__Cr_dtor_942e7(this) }
}

impl rt::Destroy for pair<vector_i8, vector_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<vector_i8, vector_i32>) { pair::<vector_i8, vector_i32>::__Cr_dtor_942e7(this) }
}

impl rt::Destroy for pair_3bd7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_3bd7) { pair_3bd7::__Cr_dtor_590d2(this) }
}

impl pair_3bd7 {
    #[inline]
    pub unsafe fn __Cr_dtor_590d2(this: *mut Self) {
        PolymorphicMatcher::<HasSubstrMatcher_string>::testing_dtor_0388e(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_pair_3bd7_ref(this: *mut Self, p1: *const Self) {
        PolymorphicMatcher::<HasSubstrMatcher_string>::testing_ctor_PolymorphicMatcher_HasSubstrMatcher_string_ref_0baa4(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = (*p1).second;
    }

    #[inline]
    pub unsafe fn ctor_5e62(
        this: *mut Self,
        __u1: *mut PolymorphicMatcher<HasSubstrMatcher_string>,
        __u2: *mut LineAndColumn,
    ) {
        PolymorphicMatcher::<HasSubstrMatcher_string>::testing_ctor_PolymorphicMatcher_HasSubstrMatcher_string_ref_0baa4(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn ctor_68ef(
        this: *mut Self,
        __u1: *mut PolymorphicMatcher<HasSubstrMatcher_string>,
        __u2: *mut LineAndColumn,
    ) {
        PolymorphicMatcher::<HasSubstrMatcher_string>::testing_ctor_PolymorphicMatcher_HasSubstrMatcher_string_ref_9d523(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl rt::Destroy for pair_Local_Promise_45d0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_Local_Promise_45d0) { pair_Local_Promise_45d0::__Cr_dtor_b382b(this) }
}

impl rt::Destroy for pair<VirtualMemory, unique_ptr_BoundedPageAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<VirtualMemory, unique_ptr_BoundedPageAllocator>) {
        pair::<VirtualMemory, unique_ptr_BoundedPageAllocator>::__Cr_dtor_6bbfd(this)
    }
}

impl pair<VirtualMemory, unique_ptr_BoundedPageAllocator> {
    #[inline]
    pub unsafe fn __Cr_dtor_6bbfd(this: *mut Self) {
        unique_ptr_BoundedPageAllocator::__Cr_dtor_258c0(&raw mut (*this).second);
        VirtualMemory::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_VirtualMemory_5f6f(
        this: *mut Self,
        __u1: *mut VirtualMemory,
        __u2: *mut unique_ptr_BoundedPageAllocator,
    ) {
        VirtualMemory::ctor_VirtualMemory_ref(&raw mut (*this).first, __u1);
        (*this).second = unique_ptr_BoundedPageAllocator::new(__u2);
    }
}

impl pair<vector_i32, vector_i32> {
    #[inline]
    pub unsafe fn ctor_pair_vector_i32_vector_i32_ref(this: *mut Self, p1: *const Self) {
        vector_i32::__Cr_ctor_T_b7b0f(&raw mut (*this).first, &raw const (*p1).first);
        vector_i32::__Cr_ctor_T_b7b0f(&raw mut (*this).second, &raw const (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_cfd2(this: *mut Self, __t1: *const vector_i32, __t2: *const vector_i32) {
        vector_i32::__Cr_ctor_T_b7b0f(&raw mut (*this).first, __t1);
        vector_i32::__Cr_ctor_T_b7b0f(&raw mut (*this).second, __t2);
    }
}

impl pair_const_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn ctor_pair_const_i32_MoveOnlyType_i32_ref(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        MoveOnlyType::<i32>::ctor(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_i32_ref_MoveOnlyType_i32_0(this: *mut Self, __u1: i32, __u2: *mut MoveOnlyType<i32>) {
        (*this).first = __u1;
        MoveOnlyType::<i32>::ctor(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_27422(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_7b6a0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_7b6a0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const i32>(__first_args), second: MoveOnlyType::<i32>::new() }
    }
}

impl pair_const_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn ctor_pair_const_usize_MoveOnlyType_usize_ref(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        MoveOnlyType::<usize>::ctor_MoveOnlyType_usize_ref(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_usize_ref_MoveOnlyType_usize_0(this: *mut Self, __u1: usize, __u2: *mut MoveOnlyType<usize>) {
        (*this).first = __u1;
        MoveOnlyType::<usize>::ctor_MoveOnlyType_usize_ref(&raw mut (*this).second, __u2);
    }
}

impl pair_const_string_Value {
    #[inline]
    pub unsafe fn ctor_pair_string_Value_ref(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        Json_ctor_Value_ref_6eaf1(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_string_Value_0_string_ref(this: *mut Self, __u1: *mut basic_string<i8>, __u2: *mut Value) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        Json_ctor_Value_ref_6eaf1(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_const_string_Value_0(this: *mut Self, __p: *const pair_const_string_Value) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*__p).first);
        Json_ctor_Value_ref_e9d08(&raw mut (*this).second, &raw const (*__p).second);
    }

    #[inline]
    pub unsafe fn ctor_string_Value_0(this: *mut Self, __p: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*__p).first);
        Json_ctor_Value_ref_6eaf1(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_const_string_f1fd {
    #[inline]
    pub unsafe fn ctor_pair_string_unique_ptr_MoveOnlyAny_ref(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        (*this).second = unique_ptr_MoveOnlyAny::new(&raw mut (*p1).second);
    }
}

impl pair<SmallMap_a279_iterator, bool> {
    #[inline]
    pub unsafe fn new_1608() -> Self { Self { first: SmallMap_a279_iterator::new(), second: false } }
}

impl pair<vector_i8, vector_i32> {
    #[inline]
    pub unsafe fn ctor_a8f1(this: *mut Self, __t1: *const vector_i8, __t2: *const vector_i32) {
        vector_i8::__Cr_ctor_T_02379(&raw mut (*this).first, __t1);
        vector_i32::__Cr_ctor_T_b7b0f(&raw mut (*this).second, __t2);
    }
}

impl pair_12d1 {
    #[inline]
    pub unsafe fn new_648e(__u1: *const variant_37e9, __u2: *const variant_37e9) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_view_string_view {
    #[inline]
    pub unsafe fn new_string_view_ref_string_ref_0(
        __u1: basic_string_view<i8, char_traits_i8>,
        __u2: *const basic_string<i8>,
    ) -> Self {
        Self { first: __u1, second: <basic_string<i8>>::to_string_view(__u2) }
    }

    #[inline]
    pub unsafe fn new_string_view_ref_string_0(
        __u1: basic_string_view<i8, char_traits_i8>,
        __u2: *mut basic_string<i8>,
    ) -> Self {
        Self { first: __u1, second: <basic_string<i8>>::to_string_view(__u2) }
    }
}

impl pair<ValueType, bool> {
    #[inline]
    pub unsafe fn new_IndependentValueType_ref_bool_0(__u1: IndependentValueType, __u2: bool) -> Self {
        Self { first: __u1.to_ValueType(), second: __u2 }
    }
}

impl pair<Option<unsafe fn()>, Option<unsafe fn()>> {
    #[inline]
    pub unsafe fn new_mutrtcvoid_mutrtcvoid_0(__u1: *mut *mut rt::c_void, __u2: *mut *mut rt::c_void) -> Self {
        Self { first: None, second: None }
    }
}

impl pair_const_string_bool {
    #[inline]
    pub unsafe fn ctor_i8_ptr_bool_0(this: *mut Self, __p: *mut pair<*mut i8, bool>) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, (*__p).first, rt::zeroed!(allocator<i8>));
        (*this).second = (*__p).second;
    }
}

impl pair_c1c7 {
    #[inline]
    pub unsafe fn new_13c1(__p: pair<__tree_const_iterator_ff28, __tree_const_iterator_ff28>) -> Self {
        Self {
            first: __map_const_iterator::<__tree_const_iterator_ff28>::__Cr_new_T_dfe2f(__p.first),
            second: __map_const_iterator::<__tree_const_iterator_ff28>::__Cr_new_T_dfe2f(__p.second),
        }
    }
}

impl pair_string_Handle_Object {
    #[inline]
    pub unsafe fn ctor_const_i8_ptr_Handle_Smi_0(this: *mut Self, __p: *mut pair_const_i8_ptr_Handle_Smi) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, (*__p).first, rt::zeroed!(allocator<i8>));
        (*this).second = Handle::<Object>::new_T_172::<Smi>((*__p).second);
    }

    #[inline]
    pub unsafe fn ctor_string_Handle_Smi_0(this: *mut Self, __p: *mut pair_string_Handle_Smi) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = Handle::<Object>::new_T_172::<Smi>((*__p).second);
    }
}

impl pair_158c {
    #[inline]
    pub unsafe fn new_Handle_String__e387(__p: pair_Handle_String__f3fb) -> Self {
        Self {
            first: DirectHandle::<String_>::internal_new_T_674_f08ef(__p.first),
            second: MaybeDirectHandle::<String_>::internal_new_T_271_1b3f5(__p.second),
        }
    }
}

impl pair<i32, i32> {
    #[inline]
    pub unsafe fn new_i32_ref_i32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut i32>,
        mut __second_args: __Cr_tuple_39ed7<*const i32>,
    ) -> Self {
        Self::new_i32_ref_i32_ref_0_0(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }

    #[inline]
    pub unsafe fn new_i32_ref_i32_ref_0_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut i32>,
        __second_args: *mut __Cr_tuple_39ed7<*const i32>,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut i32>(__first_args),
            second: *__Cr_get_T_1086_dd313::<*const i32>(__second_args),
        }
    }
}

impl pair_const_i32_string {
    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_05256(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_49ce8(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_49ce8(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*mut i32>(__first_args);
        <basic_string<i8>>::ctor(&raw mut (*this).second);
    }
}

impl pair<i32, String16> {
    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_0e203(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_24f97(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_24f97(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*mut i32>(__first_args);
        String16::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_CachedKey {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_d7b0e(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_d17c3(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_d17c3(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        (*this).second = CachedKey::new();
    }
}

impl pair_const_string_JsonValue {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_7e249(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_2753a(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_2753a(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__first_args),
        );
        (*this).second = rt::zeroed!(JsonValue);
        JsonValue::ctor(&raw mut (*this).second);
    }
}

impl pair<u32, BranchHintMap> {
    #[inline]
    pub unsafe fn __Cr_new_u32_ref_piecewise_construct_t_tuple_u32_ref_tuple_213_6ef28(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut u32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_u32_ref_0_piecewise_construct_t_tuple_u32_ref_ref_tuple_r_dca80(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_u32_ref_0_piecewise_construct_t_tuple_u32_ref_ref_tuple_r_dca80(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut u32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*mut u32>(__first_args), second: BranchHintMap::new() }
    }
}

impl pair<i32, MockNodeInfo> {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_e7f35(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_d605a(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_d605a(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const i32>(__first_args), second: MockNodeInfo::new() }
    }
}

impl pair<u32, MockAvailableExpression> {
    #[inline]
    pub unsafe fn __Cr_new_u32_ref_piecewise_construct_t_tuple_u32_ref_tuple_213_97cdc(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const u32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_u32_ref_0_piecewise_construct_t_tuple_u32_ref_ref_tuple_r_ecf83(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_u32_ref_0_piecewise_construct_t_tuple_u32_ref_ref_tuple_r_ecf83(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const u32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const u32>(__first_args), second: MockAvailableExpression::new() }
    }
}

// [pairs.spec], specialized algorithms

#[inline]
pub unsafe fn op_eq_const_Key_Key_const_Key_Key(
    __x: *const pair<InterpreterState_Key, InterpreterState_Key>,
    __y: *const pair<InterpreterState_Key, InterpreterState_Key>,
) -> bool {
    (*__x).first.op_eq((*__y).first) && (*__x).second.op_eq((*__y).second)
}

#[inline]
pub unsafe fn op_eq_u32_u8_u32_u8(__x: pair<u32, u8>, __y: pair<u32, u8>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_cmp_usize_i32_usize_i32(__x: pair<usize, i32>, __y: pair<usize, i32>) -> strong_ordering {
    let c = Lambda::call_usize_usize(__synth_three_way_.p(), __x.first, __y.first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Lambda::__Cr_call_T_T_const_28_aacb5(__synth_three_way_.p(), __x.second, __y.second)
}

#[inline]
pub unsafe fn make_pair_string_Handle_Smi(
    ret: *mut pair_string_Handle_Smi,
    __t1: *mut basic_string<i8>,
    __t2: *mut Handle<Smi>,
) {
    pair_string_Handle_Smi::__Cr_ctor_string_ref_T_155_c3e8b(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_9688(
    __t1: *mut unique_ptr_MaglevCompilationInfo,
    __t2: *mut *mut Graph,
) -> pair<unique_ptr_MaglevCompilationInfo, *mut Graph> {
    pair::<unique_ptr_MaglevCompilationInfo, *mut Graph>::__Cr_new_T_T_155_7158f(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_VirtualMemory_2739(
    ret: *mut pair<VirtualMemory, unique_ptr_BoundedPageAllocator>,
    __t1: *mut VirtualMemory,
    __t2: *mut unique_ptr_BoundedPageAllocator,
) {
    pair::<VirtualMemory, unique_ptr_BoundedPageAllocator>::ctor_VirtualMemory_5f6f(ret, __t1, __t2);
}
