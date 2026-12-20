// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/variant

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_local_handle::{Local_Value, Local_WasmModuleObject};
use crate::lib::__functional::operations::equal_to;
use crate::lib::__fwd::variant::variant_npos;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::__variant::monostate::monostate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err__TemporalError,
    Err__monostate, Ok__OwnedRelativeTo, Ok__TimeZone, Ok__bool, Ok__f64, Ok__i8, Ok__isize, Ok__string, Ok__unique_ptr_Duration,
    Ok__unique_ptr_Instant, Ok__unique_ptr_ParsedDate, Ok__unique_ptr_ParsedDateTime, Ok__unique_ptr_ParsedZonedDateTime, Ok__unique_ptr_PlainDate,
    Ok__unique_ptr_PlainDateTime, Ok__unique_ptr_PlainMonthDay, Ok__unique_ptr_PlainTime, Ok__unique_ptr_PlainYearMonth, Ok__unique_ptr_Provider,
Ok__unique_ptr_ZonedDateTime};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::js_operator::{hash_value_Lambda, op_shl_Lambda};
use crate::src::compiler::js_type_hint_lowering::JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda;
use crate::src::compiler::turboshaft::index::{OpIndex, V_Float32, V_Word, V_Word32, V_Word64};
use crate::src::compiler::turboshaft::operation_matcher::{
    OptionMatch_Assumption_Wildcard, OptionMatch_RegisterRepresentation_Wildcard,
    OptionMatch_WordRepresentation_Wildcard, ValueMatch_Float32_1_Wildcard, ValueMatch_Word32_1_Wildcard,
    ValueMatch_Word64_1_Wildcard, ValueMatch_Word_0_Wildcard, detail_OptionMatch_Kind_Wildcard_456e1,
    detail_OptionMatch_Kind_Wildcard_b3c1e,
};
use crate::src::compiler::turboshaft::operations::{ChangeOp_Assumption, ChangeOp_Kind, WordBinopOp_Kind};
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, WordRepresentation};
use crate::src::copies::lib::__memory::construct_at::{__construct_at_223d, __construct_at_46ee};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_BinaryOperationHint_ref_Lambda_ref_BinaryOperationHint_ref_88_58081,
    __Cr___invoke_Lambda_BinaryOperationHint_ref_Lambda_ref_BinaryOperationHint_ref_88_91cb2,
    __Cr___invoke_Lambda_BinaryOperationHint_ref_Lambda_ref_BinaryOperationHint_ref_88_c91cc,
    __Cr___invoke_Lambda_CompareOperationHint_ref_Lambda_ref_CompareOperationHint_ref_88_075c7,
    __Cr___invoke_Lambda_CompareOperationHint_ref_Lambda_ref_CompareOperationHint_ref_88_0c3a0,
    __Cr___invoke_Lambda_CompareOperationHint_ref_Lambda_ref_CompareOperationHint_ref_88_29a33,
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_768fc,
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_7edd4,
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_a67e8, __invoke_1f66, __invoke_Lambda_0642,
    __invoke_Lambda_124f, __invoke_Lambda_764b, __invoke_Lambda_85ed, __invoke_Lambda_9975, __invoke_Lambda_9c53,
    __invoke_Lambda___alt_0_Ok__string_ref, __invoke_Lambda_afae, __invoke_Lambda_b927, __invoke_Lambda_c04e,
    __invoke_Lambda_c81c, __invoke_Lambda_c9f1, __invoke_Lambda_cb09, __invoke_Lambda_dcd6, __invoke_b750,
    __invoke_c78e, __invoke_cfae, __invoke_d52c, __invoke_e0ed,
};
use crate::src::copies::lib::__utility::in_place::{
    in_place_index_0, in_place_index_1, in_place_index_2, in_place_index_3, in_place_index_t_0, in_place_index_t_1,
    in_place_index_t_2, in_place_index_t_3,
};
use crate::src::copies::lib::__utility::pair::pair_Register_ValueKind;
use crate::src::heap::spaces::{LargePageIterator, PageIterator};
use crate::src::logging::counters::{
    DelayedCounterUpdates_HistogramUpdate, DelayedCounterUpdates_StatsCounterUpdate,
    DelayedCounterUpdates_TimedHistogramUpdate,
};
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

// Light N-dimensional array of function pointers. Used in place of std::array to avoid
// adding a dependency.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __farray_fn_3 {
    pub __buf_: [Option<
        unsafe fn(
            *mut __variant___value_visitor___convert_to_bool_equal_to,
            *const __base_0_monostate_f173,
            *const __base_0_monostate_f173,
        ) -> bool,
    >; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_132ec {
    pub __buf_: [Option<unsafe fn(*mut __dtor_217f___destroy_Lambda, *mut __base_1_Ok__string_Err__TemporalError)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_e7153 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_e400___destroy_Lambda, *mut __base_1_35f7)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_5a2ba {
    pub __buf_: [Option<unsafe fn(*mut __dtor_9a8d___destroy_Lambda, *mut __base_1_a0c7)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_ba7f4 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_7ffd___destroy_Lambda, *mut __base_1_6b92)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_499a3 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_8d8c___destroy_Lambda, *mut __base_1_ffd6)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_bfe84 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_f6d5___destroy_Lambda, *mut __base_1_3fdb)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_326ac {
    pub __buf_: [Option<unsafe fn(*mut __dtor_2379___destroy_Lambda, *mut __base_1_09c9)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_79d45 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_fdb0___destroy_Lambda, *mut __base_1_c10e)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_74d38 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_18ac___destroy_Lambda, *mut __base_1_d2eb)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_a7292 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_5192___destroy_Lambda, *mut __base_1_bf79)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_22a14 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_92ab___destroy_Lambda, *mut __base_1_bb6b)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_ff6e6 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_208a___destroy_Lambda, *mut __base_1_022d)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_2b30f {
    pub __buf_: [Option<unsafe fn(*mut __dtor_9234___destroy_Lambda, *mut __base_1_556e)>; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___farray_fn_2_4b293 {
    pub __buf_: [Option<unsafe fn(*mut __dtor_37d9___destroy_Lambda, *mut __base_1_5b56)>; 2],
}

impl __farray_fn_3 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<
        unsafe fn(
            *mut __variant___value_visitor___convert_to_bool_equal_to,
            *const __base_0_monostate_f173,
            *const __base_0_monostate_f173,
        ) -> bool,
    > {
        (&raw const (*this).__buf_
            as *const Option<
                unsafe fn(
                    *mut __variant___value_visitor___convert_to_bool_equal_to,
                    *const __base_0_monostate_f173,
                    *const __base_0_monostate_f173,
                ) -> bool,
            >)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_132ec {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_217f___destroy_Lambda, *mut __base_1_Ok__string_Err__TemporalError)> {
        (&raw const (*this).__buf_
            as *const Option<unsafe fn(*mut __dtor_217f___destroy_Lambda, *mut __base_1_Ok__string_Err__TemporalError)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_e7153 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_e400___destroy_Lambda, *mut __base_1_35f7)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_e400___destroy_Lambda, *mut __base_1_35f7)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_5a2ba {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_9a8d___destroy_Lambda, *mut __base_1_a0c7)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_9a8d___destroy_Lambda, *mut __base_1_a0c7)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_ba7f4 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_7ffd___destroy_Lambda, *mut __base_1_6b92)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_7ffd___destroy_Lambda, *mut __base_1_6b92)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_499a3 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_8d8c___destroy_Lambda, *mut __base_1_ffd6)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_8d8c___destroy_Lambda, *mut __base_1_ffd6)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_bfe84 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_f6d5___destroy_Lambda, *mut __base_1_3fdb)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_f6d5___destroy_Lambda, *mut __base_1_3fdb)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_326ac {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_2379___destroy_Lambda, *mut __base_1_09c9)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_2379___destroy_Lambda, *mut __base_1_09c9)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_79d45 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_fdb0___destroy_Lambda, *mut __base_1_c10e)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_fdb0___destroy_Lambda, *mut __base_1_c10e)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_74d38 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_18ac___destroy_Lambda, *mut __base_1_d2eb)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_18ac___destroy_Lambda, *mut __base_1_d2eb)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_a7292 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_5192___destroy_Lambda, *mut __base_1_bf79)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_5192___destroy_Lambda, *mut __base_1_bf79)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_22a14 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_92ab___destroy_Lambda, *mut __base_1_bb6b)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_92ab___destroy_Lambda, *mut __base_1_bb6b)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_ff6e6 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_208a___destroy_Lambda, *mut __base_1_022d)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_208a___destroy_Lambda, *mut __base_1_022d)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_2b30f {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_9234___destroy_Lambda, *mut __base_1_556e)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_9234___destroy_Lambda, *mut __base_1_556e)>)
            .add(__n)
    }
}

impl __Cr___farray_fn_2_4b293 {
    #[inline]
    pub unsafe fn op_index(
        this: *const Self,
        __n: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_37d9___destroy_Lambda, *mut __base_1_5b56)> {
        (&raw const (*this).__buf_ as *const Option<unsafe fn(*mut __dtor_37d9___destroy_Lambda, *mut __base_1_5b56)>)
            .add(__n)
    }
}

#[inline]
pub unsafe fn __throw_bad_variant_access(__msg: *const i8) -> ! {
    __libcpp_verbose_abort_87ddb(c"bad_variant_access was thrown in -fno-exceptions mode: %s".as_ptr(), __msg)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __valueless_t {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union {
    pub _empty: u8,
}

impl __union {
    #[inline]
    pub unsafe fn __get_alt_a8c9(
        __v: *const __union_0_0_monostate_f731,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_monostate {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_e90f(
        __v: *const __union_0_0_078a,
        p2: in_place_index_t_0,
    ) -> *const __alt_0_HistogramUpdate {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_cc2b(
        __v: *const __union_0_1_038a,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_CompareOperationHint {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_500a(
        __v: *const __union_0_1_b4ed,
        p2: in_place_index_t_0,
    ) -> *const __alt_1_TimedHistogramUpdate {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_ff39(
        __v: *const __union_0_2_BinaryOperationHint,
        p2: in_place_index_t_0,
    ) -> *const __alt_2_BinaryOperationHint {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_7979(
        __v: *const __union_0_2_StatsCounterUpdate,
        p2: in_place_index_t_0,
    ) -> *const __alt_2_StatsCounterUpdate {
        &raw const (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_99c6(
        __v: *mut __union_1_0_Ok__string_ed4d,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__string {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_c0db(
        __v: *mut __union_1_0_Ok__string_ed4d,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__string {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_7918(
        __v: *mut __union_1_0_6e19,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_Duration {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_55b2(
        __v: *mut __union_1_0_6e19,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_Duration {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_71a0(
        __v: *mut __union_1_0_9039,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_Instant {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_892e___union_1_0_9039_ref(
        __v: *mut __union_1_0_9039,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_Instant {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_567b(
        __v: *mut __union_1_0_8c1f,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_ParsedDate {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_4e3d(
        __v: *mut __union_1_0_8c1f,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_ParsedDate {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_2ce4(
        __v: *mut __union_1_0_abd6,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_ParsedDateTime {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_2570(
        __v: *mut __union_1_0_abd6,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_ParsedDateTime {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_7763(__v: *mut __union_1_0_fa01, p2: in_place_index_t_0) -> *mut __alt_0_cfa0 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_60d1(__v: *mut __union_1_0_fa01, p2: in_place_index_t_0) -> *mut __alt_0_cfa0 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_d99a(
        __v: *mut __union_1_0_0bd9,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_PlainDate {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_c4a1(
        __v: *mut __union_1_0_0bd9,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_PlainDate {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_abc5(
        __v: *mut __union_1_0_c846,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_PlainDateTime {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_32c8(
        __v: *mut __union_1_0_c846,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_PlainDateTime {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_5660(
        __v: *mut __union_1_0_71a5,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_PlainMonthDay {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_57b5(
        __v: *mut __union_1_0_71a5,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_PlainMonthDay {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_2d73(
        __v: *mut __union_1_0_f38e,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_PlainTime {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_4e59(
        __v: *mut __union_1_0_f38e,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_PlainTime {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_82e1(
        __v: *mut __union_1_0_4829,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_PlainYearMonth {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_892e(
        __v: *mut __union_1_0_4829,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_PlainYearMonth {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_5073(
        __v: *mut __union_1_0_0054,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_Provider {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_2f26(
        __v: *mut __union_1_0_0054,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_Provider {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_f91c(
        __v: *mut __union_1_0_f45c,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_ZonedDateTime {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_074f(
        __v: *mut __union_1_0_f45c,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__unique_ptr_ZonedDateTime {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_1fdc(
        __v: *mut __union_1_0_ca76,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__OwnedRelativeTo {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_eb29(
        __v: *mut __union_1_0_ca76,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__OwnedRelativeTo {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt___union_1_1_Err__TemporalError(
        __v: *mut __union_1_1_Err__TemporalError,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_Err__TemporalError {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_2e2c(
        __v: *mut __union_0_0_i32_pair_Register_ValueKind,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_i32 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_083d(
        __v: *mut __union_0_0_Ok__bool_Err__TemporalError,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__bool {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_77ed(
        __v: *mut __union_0_0_Ok__f64_Err__TemporalError,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__f64 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_9dc8(
        __v: *mut __union_0_0_Ok__isize_Err__TemporalError,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__isize {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_fd13(
        __v: *mut __union_0_0_Ok__i8_Err__TemporalError,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__i8 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_a9fa(
        __v: *mut __union_0_0_Ok__TimeZone_d7b8,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_Ok__TimeZone {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_df43(
        __v: *mut __union_0_0_PageIterator_22c9,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_PageIterator {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_dda3(
        __v: *mut __union_0_0_WasmValue_MessageTemplate,
        p2: in_place_index_t_0,
    ) -> *mut __alt_0_WasmValue {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_0668(
        __v: *mut __union_0_1_pair_Register_ValueKind,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_pair_Register_ValueKind {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_0_1_Err__TemporalError(
        __v: *mut __union_0_1_Err__TemporalError,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_Err__TemporalError {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_0_1_MessageTemplate_ref(
        __v: *mut __union_0_1_MessageTemplate,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_MessageTemplate {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_3a05(
        __v: *mut __union_0_1_LargePageIterator,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_LargePageIterator {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_d026(
        __v: *mut __union_0_1_Assumption_Assumption_ptr,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_Assumption {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_1_Kind_Kind_ptr_ref___union_0_1_Kind_Kind_ptr_ref_in_place_index_t__ffb03(
        __v: *mut __variant_detail___union_0_1_Kind_Kind_ptr_28243,
        p2: in_place_index_t_0,
    ) -> *mut __variant_detail___alt_1_Kind_75262 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_de9f(
        __v: *mut __union_0_1_OpIndex_OpIndex_ptr_f32,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_OpIndex {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_82d3(
        __v: *mut __union_0_1_OpIndex_OpIndex_ptr_u32,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_OpIndex {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_1d60(
        __v: *mut __union_0_1_OpIndex_OpIndex_ptr_usize,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_OpIndex {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_ce50(
        __v: *mut __union_0_1_OpIndex_OpIndex_ptr,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_OpIndex {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_ac6b(
        __v: *mut __union_0_1_17ff,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_RegisterRepresentation {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_1_Kind_Kind_ptr_ref___union_0_1_Kind_Kind_ptr_ref_in_place_index_t__8d0d1(
        __v: *mut __variant_detail___union_0_1_Kind_Kind_ptr_33cf8,
        p2: in_place_index_t_0,
    ) -> *mut __variant_detail___alt_1_Kind_ce9c4 {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt_2868(
        __v: *mut __union_0_1_b154,
        p2: in_place_index_t_0,
    ) -> *mut __alt_1_WordRepresentation {
        (*__v).__head()
    }

    #[inline]
    pub unsafe fn __get_alt___union_0_2_Assumption_ptr_ref(
        __v: *mut __union_0_2_Assumption_ptr,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_Assumption_ptr {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_2_Kind_ptr_ref___union_0_2_Kind_ptr_ref_in_place_index_t_0_476_d6487(
        __v: *mut __variant_detail___union_0_2_Kind_ptr_3baa3,
        p2: in_place_index_t_0,
    ) -> *mut __variant_detail___alt_2_Kind_ptr_464db {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_0_2_OpIndex_ptr_f32_ref(
        __v: *mut __union_0_2_OpIndex_ptr_f32,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_OpIndex_ptr {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_0_2_OpIndex_ptr_u32_ref(
        __v: *mut __union_0_2_OpIndex_ptr_u32,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_OpIndex_ptr {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_d12c(
        __v: *mut __union_0_2_OpIndex_ptr_usize,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_OpIndex_ptr {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_0_2_OpIndex_ptr_ref(
        __v: *mut __union_0_2_OpIndex_ptr,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_OpIndex_ptr {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_b5ee(
        __v: *mut __union_0_2_RegisterRepresentation_ptr,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_RegisterRepresentation_ptr {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_2_Kind_ptr_ref___union_0_2_Kind_ptr_ref_in_place_index_t_0_476_fa9e9(
        __v: *mut __variant_detail___union_0_2_Kind_ptr_63df5,
        p2: in_place_index_t_0,
    ) -> *mut __variant_detail___alt_2_Kind_ptr_ceb51 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_6f99(
        __v: *mut __union_0_2_WordRepresentation_ptr,
        p2: in_place_index_t_0,
    ) -> *mut __alt_2_WordRepresentation_ptr {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_0_3_f32_ref(__v: *mut __union_0_3_f32, p2: in_place_index_t_0) -> *mut __alt_3_f32 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_0_3_u32_ref(__v: *mut __union_0_3_u32, p2: in_place_index_t_0) -> *mut __alt_3_u32 {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt___union_0_3_usize_ref(
        __v: *mut __union_0_3_usize,
        p2: in_place_index_t_0,
    ) -> *mut __alt_3_usize {
        &raw mut (*__v).__head
    }

    #[inline]
    pub unsafe fn __get_alt_4562(
        __v: *const __union_0_0_monostate_f731,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_CompareOperationHint {
        Self::__get_alt_cc2b((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_6411(
        __v: *const __union_0_0_monostate_f731,
        p2: in_place_index_t_2,
    ) -> *const __alt_2_BinaryOperationHint {
        Self::__get_alt_0f91((*__v).__tail(), in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_e1e7(
        __v: *const __union_0_0_078a,
        p2: in_place_index_t_1,
    ) -> *const __alt_1_TimedHistogramUpdate {
        Self::__get_alt_500a(&raw const (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_ff40(
        __v: *const __union_0_0_078a,
        p2: in_place_index_t_2,
    ) -> *const __alt_2_StatsCounterUpdate {
        Self::__get_alt_1adc(&raw const (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_0f91(
        __v: *const __union_0_1_038a,
        p2: in_place_index_t_1,
    ) -> *const __alt_2_BinaryOperationHint {
        Self::__get_alt_ff39((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1adc(
        __v: *const __union_0_1_b4ed,
        p2: in_place_index_t_1,
    ) -> *const __alt_2_StatsCounterUpdate {
        Self::__get_alt_7979((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_a6d9(
        __v: *mut __union_1_0_Ok__string_ed4d,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_ed6b(
        __v: *mut __union_1_0_6e19,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_980b(
        __v: *mut __union_1_0_9039,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_3c46(
        __v: *mut __union_1_0_8c1f,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_97d6(
        __v: *mut __union_1_0_abd6,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_3bd2(
        __v: *mut __union_1_0_fa01,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_c6d4(
        __v: *mut __union_1_0_0bd9,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_a897(
        __v: *mut __union_1_0_c846,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_af5f(
        __v: *mut __union_1_0_71a5,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_cf51(
        __v: *mut __union_1_0_f38e,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1506(
        __v: *mut __union_1_0_4829,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_01df(
        __v: *mut __union_1_0_f45c,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_7fb5(
        __v: *mut __union_1_0_ca76,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_1_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_d072(
        __v: *mut __union_0_0_i32_pair_Register_ValueKind,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_pair_Register_ValueKind {
        Self::__get_alt_0668((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1482(
        __v: *mut __union_0_0_Ok__bool_Err__TemporalError,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_0_1_Err__TemporalError(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_c45d(
        __v: *mut __union_0_0_Ok__f64_Err__TemporalError,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_0_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_29a1(
        __v: *mut __union_0_0_Ok__isize_Err__TemporalError,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_0_1_Err__TemporalError((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_e7f8(
        __v: *mut __union_0_0_Ok__i8_Err__TemporalError,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_0_1_Err__TemporalError(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_9cf8(
        __v: *mut __union_0_0_Ok__TimeZone_d7b8,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Err__TemporalError {
        Self::__get_alt___union_0_1_Err__TemporalError(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_8804(
        __v: *mut __union_0_0_PageIterator_22c9,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_LargePageIterator {
        Self::__get_alt_3a05((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_fd41(
        __v: *mut __union_0_0_Wildcard_d78d,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_Assumption {
        Self::__get_alt_d026(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_51cd(
        __v: *mut __union_0_0_Wildcard_d78d,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_Assumption_ptr {
        Self::__get_alt_910c(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_0f6b(
        __v: *mut __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_0a3a9,
        p2: in_place_index_t_1,
    ) -> *mut __variant_detail___alt_1_Kind_75262 {
        Self::__access___get_alt___union_0_1_Kind_Kind_ptr_ref___union_0_1_Kind_Kind_ptr_ref_in_place_index_t__ffb03(
            &raw mut (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_bcdf(
        __v: *mut __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_0a3a9,
        p2: in_place_index_t_2,
    ) -> *mut __variant_detail___alt_2_Kind_ptr_464db {
        Self::__access___get_alt___union_0_1_Kind_Kind_ptr_ref_1___union_0_1_Kind_Kind_ptr_ref_in_place_index_t__0bc13(
            &raw mut (*__v).__tail,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_3616(
        __v: *mut __union_0_0_Wildcard_04cc,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_RegisterRepresentation {
        Self::__get_alt_ac6b(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_00d7(
        __v: *mut __union_0_0_Wildcard_04cc,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_RegisterRepresentation_ptr {
        Self::__get_alt_c928(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_b1a3(
        __v: *mut __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_9e9a3,
        p2: in_place_index_t_1,
    ) -> *mut __variant_detail___alt_1_Kind_ce9c4 {
        Self::__access___get_alt___union_0_1_Kind_Kind_ptr_ref___union_0_1_Kind_Kind_ptr_ref_in_place_index_t__8d0d1(
            &raw mut (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_c129(
        __v: *mut __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_9e9a3,
        p2: in_place_index_t_2,
    ) -> *mut __variant_detail___alt_2_Kind_ptr_ceb51 {
        Self::__access___get_alt___union_0_1_Kind_Kind_ptr_ref_1___union_0_1_Kind_Kind_ptr_ref_in_place_index_t__d8bc0(
            &raw mut (*__v).__tail,
            in_place_index_1,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_97ab(
        __v: *mut __union_0_0_Wildcard_5c96,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_WordRepresentation {
        Self::__get_alt_2868(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_8466(
        __v: *mut __union_0_0_Wildcard_5c96,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_WordRepresentation_ptr {
        Self::__get_alt_bfe6(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_f6dd(__v: *mut __union_0_0_Wildcard_9561, p2: in_place_index_t_1) -> *mut __alt_1_OpIndex {
        Self::__get_alt_de9f(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_759e(
        __v: *mut __union_0_0_Wildcard_9561,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_OpIndex_ptr {
        Self::__get_alt_d41b(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_3faa(__v: *mut __union_0_0_Wildcard_9561, p2: in_place_index_t_3) -> *mut __alt_3_f32 {
        Self::__get_alt_22f3(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_32a7(
        __v: *mut __union_0_0_Wildcard_OpIndex_OpIndex_ptr,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_OpIndex {
        Self::__get_alt_ce50(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0681(
        __v: *mut __union_0_0_Wildcard_OpIndex_OpIndex_ptr,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_OpIndex_ptr {
        Self::__get_alt_75e5(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_481d(__v: *mut __union_0_0_Wildcard_ca23, p2: in_place_index_t_1) -> *mut __alt_1_OpIndex {
        Self::__get_alt_82d3(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_03cc(
        __v: *mut __union_0_0_Wildcard_ca23,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_OpIndex_ptr {
        Self::__get_alt_87ab___union_0_1_OpIndex_OpIndex_ptr_u32_ref(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_66ef(__v: *mut __union_0_0_Wildcard_ca23, p2: in_place_index_t_3) -> *mut __alt_3_u32 {
        Self::__get_alt_515b(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_103c(__v: *mut __union_0_0_Wildcard_37b1, p2: in_place_index_t_1) -> *mut __alt_1_OpIndex {
        Self::__get_alt_1d60(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_03ab(
        __v: *mut __union_0_0_Wildcard_37b1,
        p2: in_place_index_t_2,
    ) -> *mut __alt_2_OpIndex_ptr {
        Self::__get_alt_4e43(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_22ca(__v: *mut __union_0_0_Wildcard_37b1, p2: in_place_index_t_3) -> *mut __alt_3_usize {
        Self::__get_alt_2200(&raw mut (*__v).__tail, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_bdeb(
        __v: *mut __union_0_0_WasmValue_MessageTemplate,
        p2: in_place_index_t_1,
    ) -> *mut __alt_1_MessageTemplate {
        Self::__get_alt___union_0_1_MessageTemplate_ref((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_910c(
        __v: *mut __union_0_1_Assumption_Assumption_ptr,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_Assumption_ptr {
        Self::__get_alt___union_0_2_Assumption_ptr_ref(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_1_Kind_Kind_ptr_ref_1___union_0_1_Kind_Kind_ptr_ref_in_place_index_t__0bc13(
        __v: *mut __variant_detail___union_0_1_Kind_Kind_ptr_28243,
        p2: in_place_index_t_1,
    ) -> *mut __variant_detail___alt_2_Kind_ptr_464db {
        Self::__access___get_alt___union_0_2_Kind_ptr_ref___union_0_2_Kind_ptr_ref_in_place_index_t_0_476_d6487(
            &raw mut (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_d41b(
        __v: *mut __union_0_1_OpIndex_OpIndex_ptr_f32,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_OpIndex_ptr {
        Self::__get_alt___union_0_2_OpIndex_ptr_f32_ref(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_22f3(
        __v: *mut __union_0_1_OpIndex_OpIndex_ptr_f32,
        p2: in_place_index_t_2,
    ) -> *mut __alt_3_f32 {
        Self::__get_alt_6ee4(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_87ab___union_0_1_OpIndex_OpIndex_ptr_u32_ref(
        __v: *mut __union_0_1_OpIndex_OpIndex_ptr_u32,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_OpIndex_ptr {
        Self::__get_alt___union_0_2_OpIndex_ptr_u32_ref(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_515b(
        __v: *mut __union_0_1_OpIndex_OpIndex_ptr_u32,
        p2: in_place_index_t_2,
    ) -> *mut __alt_3_u32 {
        Self::__get_alt_4a37(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_4e43(
        __v: *mut __union_0_1_OpIndex_OpIndex_ptr_usize,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_OpIndex_ptr {
        Self::__get_alt_d12c(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_2200(
        __v: *mut __union_0_1_OpIndex_OpIndex_ptr_usize,
        p2: in_place_index_t_2,
    ) -> *mut __alt_3_usize {
        Self::__get_alt_7aae(&raw mut (*__v).__tail, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_75e5(
        __v: *mut __union_0_1_OpIndex_OpIndex_ptr,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_OpIndex_ptr {
        Self::__get_alt___union_0_2_OpIndex_ptr_ref(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_c928(
        __v: *mut __union_0_1_17ff,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_RegisterRepresentation_ptr {
        Self::__get_alt_b5ee(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __access___get_alt___union_0_1_Kind_Kind_ptr_ref_1___union_0_1_Kind_Kind_ptr_ref_in_place_index_t__d8bc0(
        __v: *mut __variant_detail___union_0_1_Kind_Kind_ptr_33cf8,
        p2: in_place_index_t_1,
    ) -> *mut __variant_detail___alt_2_Kind_ptr_ceb51 {
        Self::__access___get_alt___union_0_2_Kind_ptr_ref___union_0_2_Kind_ptr_ref_in_place_index_t_0_476_fa9e9(
            &raw mut (*__v).__tail,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_bfe6(
        __v: *mut __union_0_1_b154,
        p2: in_place_index_t_1,
    ) -> *mut __alt_2_WordRepresentation_ptr {
        Self::__get_alt_6f99(&raw mut (*__v).__tail, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_6ee4(__v: *mut __union_0_2_OpIndex_ptr_f32, p2: in_place_index_t_1) -> *mut __alt_3_f32 {
        Self::__get_alt___union_0_3_f32_ref((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_4a37(__v: *mut __union_0_2_OpIndex_ptr_u32, p2: in_place_index_t_1) -> *mut __alt_3_u32 {
        Self::__get_alt___union_0_3_u32_ref((*__v).__tail(), in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_7aae(
        __v: *mut __union_0_2_OpIndex_ptr_usize,
        p2: in_place_index_t_1,
    ) -> *mut __alt_3_usize {
        Self::__get_alt___union_0_3_usize_ref((*__v).__tail(), in_place_index_0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __access___base {
    pub _empty: u8,
}

impl __access___base {
    #[inline]
    pub unsafe fn __get_alt_0_fed7(__v: *const __base_0_monostate_f173) -> *const __alt_0_monostate {
        __union::__get_alt_a8c9(&raw const (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_62d8(__v: *const __impl_monostate_cf6f) -> *const __alt_0_monostate {
        __union::__get_alt_a8c9(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_f3b5(__v: *const __impl_HistogramUpdate_ad7a) -> *const __alt_0_HistogramUpdate {
        __union::__get_alt_e90f(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_6a5d(__v: *mut __assignment_6f48) -> *mut __alt_0_PageIterator {
        __union::__get_alt_df43(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_4e4b(__v: *mut __base_1_Ok__string_Err__TemporalError) -> *mut __alt_0_Ok__string {
        __union::__get_alt_99c6(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1dcf(__v: *mut __base_1_35f7) -> *mut __alt_0_Ok__unique_ptr_Duration {
        __union::__get_alt_7918(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3cba(__v: *mut __base_1_a0c7) -> *mut __alt_0_Ok__unique_ptr_Instant {
        __union::__get_alt_71a0(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_7b6b(__v: *mut __base_1_6b92) -> *mut __alt_0_Ok__unique_ptr_ParsedDate {
        __union::__get_alt_567b(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_f1f6(__v: *mut __base_1_ffd6) -> *mut __alt_0_Ok__unique_ptr_ParsedDateTime {
        __union::__get_alt_2ce4(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_7695(__v: *mut __base_1_3fdb) -> *mut __alt_0_cfa0 {
        __union::__get_alt_7763(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3931(__v: *mut __base_1_09c9) -> *mut __alt_0_Ok__unique_ptr_PlainDate {
        __union::__get_alt_d99a(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_56fa(__v: *mut __base_1_c10e) -> *mut __alt_0_Ok__unique_ptr_PlainDateTime {
        __union::__get_alt_abc5(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_bd11(__v: *mut __base_1_d2eb) -> *mut __alt_0_Ok__unique_ptr_PlainMonthDay {
        __union::__get_alt_5660(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_bd2e(__v: *mut __base_1_bf79) -> *mut __alt_0_Ok__unique_ptr_PlainTime {
        __union::__get_alt_2d73(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_9db7(__v: *mut __base_1_bb6b) -> *mut __alt_0_Ok__unique_ptr_PlainYearMonth {
        __union::__get_alt_82e1(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_d484(__v: *mut __base_1_022d) -> *mut __alt_0_Ok__unique_ptr_Provider {
        __union::__get_alt_5073(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3bb9(__v: *mut __base_1_556e) -> *mut __alt_0_Ok__unique_ptr_ZonedDateTime {
        __union::__get_alt_f91c(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e85e(__v: *mut __base_1_5b56) -> *mut __alt_0_Ok__OwnedRelativeTo {
        __union::__get_alt_1fdc(&raw mut (*__v).__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_6f4e(__v: *mut __impl_i32_pair_Register_ValueKind) -> *mut __alt_0_i32 {
        __union::__get_alt_2e2c(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3616(__v: *mut __impl_Ok__bool_Err__TemporalError) -> *mut __alt_0_Ok__bool {
        __union::__get_alt_083d(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_7a89(__v: *mut __impl_Ok__f64_Err__TemporalError) -> *mut __alt_0_Ok__f64 {
        __union::__get_alt_77ed(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_dafc(__v: *mut __impl_Ok__isize_Err__TemporalError) -> *mut __alt_0_Ok__isize {
        __union::__get_alt_9dc8(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_c4a7(__v: *mut __impl_Ok__i8_Err__TemporalError) -> *mut __alt_0_Ok__i8 {
        __union::__get_alt_fd13(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_eb3f(__v: *mut __impl_Ok__string_Err__TemporalError) -> *mut __alt_0_Ok__string {
        __union::__get_alt_c0db(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_01c7(__v: *mut __impl_fcff) -> *mut __alt_0_Ok__unique_ptr_Duration {
        __union::__get_alt_55b2(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_0b08(__v: *mut __impl_9daf) -> *mut __alt_0_Ok__unique_ptr_Instant {
        __union::__get_alt_892e___union_1_0_9039_ref(
            &raw mut (*__v).base.base.base.base.base.base.base.base.__data,
            in_place_index_0,
        )
    }

    #[inline]
    pub unsafe fn __get_alt_0_c670(__v: *mut __impl_ac59) -> *mut __alt_0_Ok__unique_ptr_ParsedDate {
        __union::__get_alt_4e3d(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_ccd8(__v: *mut __impl_1abf) -> *mut __alt_0_Ok__unique_ptr_ParsedDateTime {
        __union::__get_alt_2570(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_2433(__v: *mut __impl_e2bd) -> *mut __alt_0_cfa0 {
        __union::__get_alt_60d1(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_7c0f(__v: *mut __impl_8e11) -> *mut __alt_0_Ok__unique_ptr_PlainDate {
        __union::__get_alt_c4a1(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_a01b(__v: *mut __impl_2cec) -> *mut __alt_0_Ok__unique_ptr_PlainDateTime {
        __union::__get_alt_32c8(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e934(__v: *mut __impl_af1d) -> *mut __alt_0_Ok__unique_ptr_PlainMonthDay {
        __union::__get_alt_57b5(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_efc5(__v: *mut __impl_b2b2) -> *mut __alt_0_Ok__unique_ptr_PlainTime {
        __union::__get_alt_4e59(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_f5e4(__v: *mut __impl_7c45) -> *mut __alt_0_Ok__unique_ptr_PlainYearMonth {
        __union::__get_alt_892e(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_6274(__v: *mut __impl_8990) -> *mut __alt_0_Ok__unique_ptr_Provider {
        __union::__get_alt_2f26(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_0a8a(__v: *mut __impl_dcf4) -> *mut __alt_0_Ok__unique_ptr_ZonedDateTime {
        __union::__get_alt_074f(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e19f(__v: *mut __impl_cff7) -> *mut __alt_0_Ok__OwnedRelativeTo {
        __union::__get_alt_eb29(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_b997(__v: *mut __impl_Ok__TimeZone_Err__TemporalError) -> *mut __alt_0_Ok__TimeZone {
        __union::__get_alt_a9fa(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_2ef5(__v: *mut __impl_PageIterator_LargePageIterator) -> *mut __alt_0_PageIterator {
        __union::__get_alt_df43(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_0_7ae9(__v: *mut __impl_WasmValue_MessageTemplate) -> *mut __alt_0_WasmValue {
        __union::__get_alt_dda3(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_0)
    }

    #[inline]
    pub unsafe fn __get_alt_1_2908(__v: *const __base_0_monostate_f173) -> *const __alt_1_CompareOperationHint {
        __union::__get_alt_4562(&raw const (*__v).__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_27ac(__v: *const __impl_monostate_cf6f) -> *const __alt_1_CompareOperationHint {
        __union::__get_alt_4562(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_e3e5(__v: *const __impl_HistogramUpdate_ad7a) -> *const __alt_1_TimedHistogramUpdate {
        __union::__get_alt_e1e7(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_d210(__v: *mut __assignment_6f48) -> *mut __alt_1_LargePageIterator {
        __union::__get_alt_8804(&raw mut (*__v).base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_cdf4(
        __v: *mut __impl_i32_pair_Register_ValueKind,
    ) -> *mut __alt_1_pair_Register_ValueKind {
        __union::__get_alt_d072(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_a926(__v: *mut __impl_Ok__bool_Err__TemporalError) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_1482(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_26be(__v: *mut __impl_Ok__f64_Err__TemporalError) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_c45d(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_57f0(__v: *mut __impl_Ok__isize_Err__TemporalError) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_29a1(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_bbde(__v: *mut __impl_Ok__i8_Err__TemporalError) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_e7f8(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_a6d4(__v: *mut __impl_Ok__string_Err__TemporalError) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_a6d9(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_5bc1(__v: *mut __impl_fcff) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_ed6b(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_2c61(__v: *mut __impl_9daf) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_980b(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_11f7(__v: *mut __impl_ac59) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_3c46(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_5231(__v: *mut __impl_1abf) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_97d6(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_047c(__v: *mut __impl_e2bd) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_3bd2(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0162(__v: *mut __impl_8e11) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_c6d4(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_dc0e(__v: *mut __impl_2cec) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_a897(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_6192(__v: *mut __impl_af1d) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_af5f(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_a162(__v: *mut __impl_b2b2) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_cf51(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0b4a(__v: *mut __impl_7c45) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_1506(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_f5c8(__v: *mut __impl_dcf4) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_01df(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0040(__v: *mut __impl_cff7) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_7fb5(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_12d1(
        __v: *mut __impl_Ok__TimeZone_Err__TemporalError,
    ) -> *mut __alt_1_Err__TemporalError {
        __union::__get_alt_9cf8(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_aa90(__v: *mut __impl_PageIterator_LargePageIterator) -> *mut __alt_1_LargePageIterator {
        __union::__get_alt_8804(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_029a(__v: *mut __impl_Wildcard_37e2) -> *mut __alt_1_Assumption {
        __union::__get_alt_fd41(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_97e6(
        __v: *mut __variant_detail___impl_Wildcard_Kind_Kind_ptr_60c28,
    ) -> *mut __variant_detail___alt_1_Kind_75262 {
        __union::__get_alt_0f6b(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4960(__v: *mut __impl_Wildcard_9f39) -> *mut __alt_1_RegisterRepresentation {
        __union::__get_alt_3616(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_1e0c(
        __v: *mut __variant_detail___impl_Wildcard_Kind_Kind_ptr_4802a,
    ) -> *mut __variant_detail___alt_1_Kind_ce9c4 {
        __union::__get_alt_b1a3(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0295(__v: *mut __impl_Wildcard_4340) -> *mut __alt_1_WordRepresentation {
        __union::__get_alt_97ab(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_a032(__v: *mut __impl_Wildcard_OpIndex_OpIndex_ptr_f32) -> *mut __alt_1_OpIndex {
        __union::__get_alt_f6dd(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4993(__v: *mut __impl_Wildcard_OpIndex_OpIndex_ptr) -> *mut __alt_1_OpIndex {
        __union::__get_alt_32a7(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_5c58(__v: *mut __impl_Wildcard_OpIndex_OpIndex_ptr_u32) -> *mut __alt_1_OpIndex {
        __union::__get_alt_481d(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_d5d5(__v: *mut __impl_Wildcard_OpIndex_508f) -> *mut __alt_1_OpIndex {
        __union::__get_alt_103c(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_1_dad5(__v: *mut __impl_WasmValue_MessageTemplate) -> *mut __alt_1_MessageTemplate {
        __union::__get_alt_bdeb(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_1)
    }

    #[inline]
    pub unsafe fn __get_alt_2_2e74(__v: *const __base_0_monostate_f173) -> *const __alt_2_BinaryOperationHint {
        __union::__get_alt_6411(&raw const (*__v).__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_9035(__v: *const __impl_monostate_cf6f) -> *const __alt_2_BinaryOperationHint {
        __union::__get_alt_6411(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_1f88(__v: *const __impl_HistogramUpdate_ad7a) -> *const __alt_2_StatsCounterUpdate {
        __union::__get_alt_ff40(&raw const (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_c1a7(__v: *mut __impl_Wildcard_37e2) -> *mut __alt_2_Assumption_ptr {
        __union::__get_alt_51cd(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_5b6b(
        __v: *mut __variant_detail___impl_Wildcard_Kind_Kind_ptr_60c28,
    ) -> *mut __variant_detail___alt_2_Kind_ptr_464db {
        __union::__get_alt_bcdf(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_a57e(__v: *mut __impl_Wildcard_9f39) -> *mut __alt_2_RegisterRepresentation_ptr {
        __union::__get_alt_00d7(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_e21e(
        __v: *mut __variant_detail___impl_Wildcard_Kind_Kind_ptr_4802a,
    ) -> *mut __variant_detail___alt_2_Kind_ptr_ceb51 {
        __union::__get_alt_c129(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_9374(__v: *mut __impl_Wildcard_4340) -> *mut __alt_2_WordRepresentation_ptr {
        __union::__get_alt_8466(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_ad8f(__v: *mut __impl_Wildcard_OpIndex_OpIndex_ptr_f32) -> *mut __alt_2_OpIndex_ptr {
        __union::__get_alt_759e(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_5a45(__v: *mut __impl_Wildcard_OpIndex_OpIndex_ptr) -> *mut __alt_2_OpIndex_ptr {
        __union::__get_alt_0681(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_5278(__v: *mut __impl_Wildcard_OpIndex_OpIndex_ptr_u32) -> *mut __alt_2_OpIndex_ptr {
        __union::__get_alt_03cc(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_2_9b22(__v: *mut __impl_Wildcard_OpIndex_508f) -> *mut __alt_2_OpIndex_ptr {
        __union::__get_alt_03ab(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_2)
    }

    #[inline]
    pub unsafe fn __get_alt_3_8396(__v: *mut __impl_Wildcard_OpIndex_OpIndex_ptr_f32) -> *mut __alt_3_f32 {
        __union::__get_alt_3faa(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_3c4a(__v: *mut __impl_Wildcard_OpIndex_OpIndex_ptr_u32) -> *mut __alt_3_u32 {
        __union::__get_alt_66ef(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_3)
    }

    #[inline]
    pub unsafe fn __get_alt_3_c244(__v: *mut __impl_Wildcard_OpIndex_508f) -> *mut __alt_3_usize {
        __union::__get_alt_22ca(&raw mut (*__v).base.base.base.base.base.base.base.base.__data, in_place_index_3)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __access___variant {
    pub _empty: u8,
}

impl __access___variant {
    #[inline]
    pub unsafe fn __get_alt_0_334c(__v: *const variant_monostate_1e5d) -> *const __alt_0_monostate {
        __access___base::__get_alt_0_62d8(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_a82c(__v: *const variant_HistogramUpdate_4b84) -> *const __alt_0_HistogramUpdate {
        __access___base::__get_alt_0_f3b5(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_87fd(__v: *mut variant_i32_pair_Register_ValueKind) -> *mut __alt_0_i32 {
        __access___base::__get_alt_0_6f4e(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_b835(__v: *mut variant_Ok__bool_Err__TemporalError) -> *mut __alt_0_Ok__bool {
        __access___base::__get_alt_0_3616(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_17bb(__v: *mut variant_Ok__f64_Err__TemporalError) -> *mut __alt_0_Ok__f64 {
        __access___base::__get_alt_0_7a89(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_825b(__v: *mut variant_Ok__isize_Err__TemporalError) -> *mut __alt_0_Ok__isize {
        __access___base::__get_alt_0_dafc(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_c58b(__v: *mut variant_Ok__i8_Err__TemporalError) -> *mut __alt_0_Ok__i8 {
        __access___base::__get_alt_0_c4a7(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_3418(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut __alt_0_Ok__string {
        __access___base::__get_alt_0_eb3f(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_06aa(__v: *mut variant_7873) -> *mut __alt_0_Ok__unique_ptr_Duration {
        __access___base::__get_alt_0_01c7(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_73b5(__v: *mut variant_ba0a) -> *mut __alt_0_Ok__unique_ptr_Instant {
        __access___base::__get_alt_0_0b08(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_1083(__v: *mut variant_4cc7) -> *mut __alt_0_Ok__unique_ptr_ParsedDate {
        __access___base::__get_alt_0_c670(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_e0a8(__v: *mut variant_50c2) -> *mut __alt_0_Ok__unique_ptr_ParsedDateTime {
        __access___base::__get_alt_0_ccd8(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_9f34(__v: *mut variant_94bb) -> *mut __alt_0_cfa0 {
        __access___base::__get_alt_0_2433(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_84dd(__v: *mut variant_0b56) -> *mut __alt_0_Ok__unique_ptr_PlainDate {
        __access___base::__get_alt_0_7c0f(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_237e(__v: *mut variant_f66e) -> *mut __alt_0_Ok__unique_ptr_PlainDateTime {
        __access___base::__get_alt_0_a01b(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_4c9a(__v: *mut variant_217a) -> *mut __alt_0_Ok__unique_ptr_PlainMonthDay {
        __access___base::__get_alt_0_e934(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_b021(__v: *mut variant_c8e2) -> *mut __alt_0_Ok__unique_ptr_PlainTime {
        __access___base::__get_alt_0_efc5(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_d442(__v: *mut variant_3d19) -> *mut __alt_0_Ok__unique_ptr_PlainYearMonth {
        __access___base::__get_alt_0_f5e4(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_f8b2(__v: *mut variant_41cd) -> *mut __alt_0_Ok__unique_ptr_Provider {
        __access___base::__get_alt_0_6274(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_9273(__v: *mut variant_315b) -> *mut __alt_0_Ok__unique_ptr_ZonedDateTime {
        __access___base::__get_alt_0_0a8a(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_fb02(__v: *mut variant_0772) -> *mut __alt_0_Ok__OwnedRelativeTo {
        __access___base::__get_alt_0_e19f(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_de3e(__v: *mut variant_Ok__TimeZone_Err__TemporalError) -> *mut __alt_0_Ok__TimeZone {
        __access___base::__get_alt_0_b997(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_d08f(__v: *mut variant_PageIterator_LargePageIterator) -> *mut __alt_0_PageIterator {
        __access___base::__get_alt_0_2ef5(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_0_00b3(__v: *mut variant_WasmValue_MessageTemplate) -> *mut __alt_0_WasmValue {
        __access___base::__get_alt_0_7ae9(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_01a8(__v: *const variant_monostate_1e5d) -> *const __alt_1_CompareOperationHint {
        __access___base::__get_alt_1_27ac(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_aae7(__v: *const variant_HistogramUpdate_4b84) -> *const __alt_1_TimedHistogramUpdate {
        __access___base::__get_alt_1_e3e5(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_a4c5(
        __v: *mut variant_i32_pair_Register_ValueKind,
    ) -> *mut __alt_1_pair_Register_ValueKind {
        __access___base::__get_alt_1_cdf4(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4a04(__v: *mut variant_Ok__bool_Err__TemporalError) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_a926(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_30ed(__v: *mut variant_Ok__f64_Err__TemporalError) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_26be(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_7276(__v: *mut variant_Ok__isize_Err__TemporalError) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_57f0(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0e9a(__v: *mut variant_Ok__i8_Err__TemporalError) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_bbde(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_5f59(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_a6d4(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_2414(__v: *mut variant_7873) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_5bc1(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_1f13(__v: *mut variant_ba0a) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_2c61(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_b9c0(__v: *mut variant_4cc7) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_11f7(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_6a5b(__v: *mut variant_50c2) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_5231(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_4284(__v: *mut variant_94bb) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_047c(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_2027(__v: *mut variant_0b56) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_0162(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_5600(__v: *mut variant_f66e) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_dc0e(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3069(__v: *mut variant_217a) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_6192(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_9199(__v: *mut variant_c8e2) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_a162(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0795(__v: *mut variant_3d19) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_0b4a(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_447b(__v: *mut variant_315b) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_f5c8(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_95b4(__v: *mut variant_0772) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_0040(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_535b(
        __v: *mut variant_Ok__TimeZone_Err__TemporalError,
    ) -> *mut __alt_1_Err__TemporalError {
        __access___base::__get_alt_1_12d1(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_390f(__v: *mut variant_PageIterator_LargePageIterator) -> *mut __alt_1_LargePageIterator {
        __access___base::__get_alt_1_aa90(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_3a15(__v: *mut variant_Wildcard_4ba4) -> *mut __alt_1_Assumption {
        __access___base::__get_alt_1_029a(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_70f4(
        __v: *mut __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd,
    ) -> *mut __variant_detail___alt_1_Kind_75262 {
        __access___base::__get_alt_1_97e6(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_d6ba(__v: *mut variant_Wildcard_2477) -> *mut __alt_1_RegisterRepresentation {
        __access___base::__get_alt_1_4960(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0157(
        __v: *mut __Cr_variant_Wildcard_Kind_Kind_ptr_86831,
    ) -> *mut __variant_detail___alt_1_Kind_ce9c4 {
        __access___base::__get_alt_1_1e0c(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_9401(__v: *mut variant_Wildcard_de64) -> *mut __alt_1_WordRepresentation {
        __access___base::__get_alt_1_0295(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_c613(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_f32) -> *mut __alt_1_OpIndex {
        __access___base::__get_alt_1_a032(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_d189(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr) -> *mut __alt_1_OpIndex {
        __access___base::__get_alt_1_4993(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_acb4(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_u32) -> *mut __alt_1_OpIndex {
        __access___base::__get_alt_1_5c58(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_92cf(__v: *mut variant_Wildcard_OpIndex_cb55) -> *mut __alt_1_OpIndex {
        __access___base::__get_alt_1_d5d5(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_1_0d99(__v: *mut variant_WasmValue_MessageTemplate) -> *mut __alt_1_MessageTemplate {
        __access___base::__get_alt_1_dad5(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_58e7(__v: *const variant_monostate_1e5d) -> *const __alt_2_BinaryOperationHint {
        __access___base::__get_alt_2_9035(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_6700(__v: *const variant_HistogramUpdate_4b84) -> *const __alt_2_StatsCounterUpdate {
        __access___base::__get_alt_2_1f88(&raw const (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_055a(__v: *mut variant_Wildcard_4ba4) -> *mut __alt_2_Assumption_ptr {
        __access___base::__get_alt_2_c1a7(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_d5ad(
        __v: *mut __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd,
    ) -> *mut __variant_detail___alt_2_Kind_ptr_464db {
        __access___base::__get_alt_2_5b6b(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_ee97(__v: *mut variant_Wildcard_2477) -> *mut __alt_2_RegisterRepresentation_ptr {
        __access___base::__get_alt_2_a57e(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_26ac(
        __v: *mut __Cr_variant_Wildcard_Kind_Kind_ptr_86831,
    ) -> *mut __variant_detail___alt_2_Kind_ptr_ceb51 {
        __access___base::__get_alt_2_e21e(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_be35(__v: *mut variant_Wildcard_de64) -> *mut __alt_2_WordRepresentation_ptr {
        __access___base::__get_alt_2_9374(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_d63b(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_f32) -> *mut __alt_2_OpIndex_ptr {
        __access___base::__get_alt_2_ad8f(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_75e6(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr) -> *mut __alt_2_OpIndex_ptr {
        __access___base::__get_alt_2_5a45(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_17fc(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_u32) -> *mut __alt_2_OpIndex_ptr {
        __access___base::__get_alt_2_5278(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_2_53be(__v: *mut variant_Wildcard_OpIndex_cb55) -> *mut __alt_2_OpIndex_ptr {
        __access___base::__get_alt_2_9b22(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_3a32(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_f32) -> *mut __alt_3_f32 {
        __access___base::__get_alt_3_8396(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_2123(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_u32) -> *mut __alt_3_u32 {
        __access___base::__get_alt_3_3c4a(&raw mut (*__v).__impl_)
    }

    #[inline]
    pub unsafe fn __get_alt_3_fac0(__v: *mut variant_Wildcard_OpIndex_cb55) -> *mut __alt_3_usize {
        __access___base::__get_alt_3_c244(&raw mut (*__v).__impl_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __visitation___base {
    pub _empty: u8,
}

impl __visitation___base {
    #[inline]
    pub unsafe fn __visit_alt_at_9e26(
        __index: usize,
        __visitor: *mut __variant___value_visitor___convert_to_bool_equal_to,
        __vs: *const __impl_monostate_cf6f,
        __vs_4: *const __impl_monostate_cf6f,
    ) -> bool {
        rt::known(*__farray_fn_3::op_index(__base___visit_alt_at_9e26___fdiagonal.p(), __index))(
            __visitor,
            __base_0_monostate_f173::__as_base(&raw const (*__vs).base.base.base.base.base.base.base.base),
            __base_0_monostate_f173::__as_base(&raw const (*__vs_4).base.base.base.base.base.base.base.base),
        )
    }
}

pub static __base___visit_alt_at_9e26___fdiagonal: rt::Const<__farray_fn_3> = rt::Const::new(__farray_fn_3 {
    __buf_: [
        Some(
            __base___dispatcher_0_0::__dispatch_6709
                as unsafe fn(
                    *mut __variant___value_visitor___convert_to_bool_equal_to,
                    *const __base_0_monostate_f173,
                    *const __base_0_monostate_f173,
                ) -> bool,
        ),
        Some(
            __base___dispatcher_1_1::__dispatch_83b7
                as unsafe fn(
                    *mut __variant___value_visitor___convert_to_bool_equal_to,
                    *const __base_0_monostate_f173,
                    *const __base_0_monostate_f173,
                ) -> bool,
        ),
        Some(
            __base___dispatcher_2_2::__dispatch_d251
                as unsafe fn(
                    *mut __variant___value_visitor___convert_to_bool_equal_to,
                    *const __base_0_monostate_f173,
                    *const __base_0_monostate_f173,
                ) -> bool,
        ),
    ],
});

impl __visitation___base {
    #[inline]
    pub unsafe fn __visit_alt_Lambda_f239(__visitor: *mut __dtor_217f___destroy_Lambda, __vs: *mut __dtor_217f) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_892f3(
            __base___visit_alt_Lambda_f239___fmatrix.p(),
            __base_1_Ok__string_Err__TemporalError::index(__vs as *const __base_1_Ok__string_Err__TemporalError),
        ))(
            __visitor,
            __base_1_Ok__string_Err__TemporalError::__as_base(__vs as *mut __base_1_Ok__string_Err__TemporalError),
        );
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_4822(__visitor: *mut __dtor_e400___destroy_Lambda, __vs: *mut __dtor_e400) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_d17a0(
            __base___visit_alt_Lambda_4822___fmatrix.p(),
            __base_1_35f7::index(__vs as *const __base_1_35f7),
        ))(__visitor, __base_1_35f7::__as_base(__vs as *mut __base_1_35f7));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_ee18(__visitor: *mut __dtor_9a8d___destroy_Lambda, __vs: *mut __dtor_9a8d) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_b91a2(
            __base___visit_alt_Lambda_ee18___fmatrix.p(),
            __base_1_a0c7::index(__vs as *const __base_1_a0c7),
        ))(__visitor, __base_1_a0c7::__as_base(__vs as *mut __base_1_a0c7));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_4273(__visitor: *mut __dtor_7ffd___destroy_Lambda, __vs: *mut __dtor_7ffd) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_55f4e(
            __base___visit_alt_Lambda_4273___fmatrix.p(),
            __base_1_6b92::index(__vs as *const __base_1_6b92),
        ))(__visitor, __base_1_6b92::__as_base(__vs as *mut __base_1_6b92));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_c24f(__visitor: *mut __dtor_8d8c___destroy_Lambda, __vs: *mut __dtor_8d8c) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_24982(
            __base___visit_alt_Lambda_c24f___fmatrix.p(),
            __base_1_ffd6::index(__vs as *const __base_1_ffd6),
        ))(__visitor, __base_1_ffd6::__as_base(__vs as *mut __base_1_ffd6));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_cc0b(__visitor: *mut __dtor_f6d5___destroy_Lambda, __vs: *mut __dtor_f6d5) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_d3973(
            __base___visit_alt_Lambda_cc0b___fmatrix.p(),
            __base_1_3fdb::index(__vs as *const __base_1_3fdb),
        ))(__visitor, __base_1_3fdb::__as_base(__vs as *mut __base_1_3fdb));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_d43a(__visitor: *mut __dtor_2379___destroy_Lambda, __vs: *mut __dtor_2379) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_e80ec(
            __base___visit_alt_Lambda_d43a___fmatrix.p(),
            __base_1_09c9::index(__vs as *const __base_1_09c9),
        ))(__visitor, __base_1_09c9::__as_base(__vs as *mut __base_1_09c9));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_64f1(__visitor: *mut __dtor_fdb0___destroy_Lambda, __vs: *mut __dtor_fdb0) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_7b862(
            __base___visit_alt_Lambda_64f1___fmatrix.p(),
            __base_1_c10e::index(__vs as *const __base_1_c10e),
        ))(__visitor, __base_1_c10e::__as_base(__vs as *mut __base_1_c10e));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_cfbc(__visitor: *mut __dtor_18ac___destroy_Lambda, __vs: *mut __dtor_18ac) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_60de1(
            __base___visit_alt_Lambda_cfbc___fmatrix.p(),
            __base_1_d2eb::index(__vs as *const __base_1_d2eb),
        ))(__visitor, __base_1_d2eb::__as_base(__vs as *mut __base_1_d2eb));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_b73f(__visitor: *mut __dtor_5192___destroy_Lambda, __vs: *mut __dtor_5192) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_10d84(
            __base___visit_alt_Lambda_b73f___fmatrix.p(),
            __base_1_bf79::index(__vs as *const __base_1_bf79),
        ))(__visitor, __base_1_bf79::__as_base(__vs as *mut __base_1_bf79));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_772c(__visitor: *mut __dtor_92ab___destroy_Lambda, __vs: *mut __dtor_92ab) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_46bce(
            __base___visit_alt_Lambda_772c___fmatrix.p(),
            __base_1_bb6b::index(__vs as *const __base_1_bb6b),
        ))(__visitor, __base_1_bb6b::__as_base(__vs as *mut __base_1_bb6b));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_c6f7(__visitor: *mut __dtor_208a___destroy_Lambda, __vs: *mut __dtor_208a) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_e0b7f(
            __base___visit_alt_Lambda_c6f7___fmatrix.p(),
            __base_1_022d::index(__vs as *const __base_1_022d),
        ))(__visitor, __base_1_022d::__as_base(__vs as *mut __base_1_022d));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_f936(__visitor: *mut __dtor_9234___destroy_Lambda, __vs: *mut __dtor_9234) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_79d53(
            __base___visit_alt_Lambda_f936___fmatrix.p(),
            __base_1_556e::index(__vs as *const __base_1_556e),
        ))(__visitor, __base_1_556e::__as_base(__vs as *mut __base_1_556e));
    }

    #[inline]
    pub unsafe fn __visit_alt_Lambda_add2(__visitor: *mut __dtor_37d9___destroy_Lambda, __vs: *mut __dtor_37d9) {
        rt::known(*Self::__visitation___at_fn_2___farray_fn_2_ref_usize_526_2581d(
            __base___visit_alt_Lambda_add2___fmatrix.p(),
            __base_1_5b56::index(__vs as *const __base_1_5b56),
        ))(__visitor, __base_1_5b56::__as_base(__vs as *mut __base_1_5b56));
    }
}

pub static __base___visit_alt_Lambda_4273___fmatrix: rt::Const<__Cr___farray_fn_2_ba7f4> =
    rt::Const::new(__Cr___farray_fn_2_ba7f4 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_1695
                    as unsafe fn(*mut __dtor_7ffd___destroy_Lambda, *mut __base_1_6b92),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_35a8
                    as unsafe fn(*mut __dtor_7ffd___destroy_Lambda, *mut __base_1_6b92),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_b73f___fmatrix: rt::Const<__Cr___farray_fn_2_a7292> =
    rt::Const::new(__Cr___farray_fn_2_a7292 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_4f64
                    as unsafe fn(*mut __dtor_5192___destroy_Lambda, *mut __base_1_bf79),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_7778
                    as unsafe fn(*mut __dtor_5192___destroy_Lambda, *mut __base_1_bf79),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_c6f7___fmatrix: rt::Const<__Cr___farray_fn_2_ff6e6> =
    rt::Const::new(__Cr___farray_fn_2_ff6e6 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_cc55
                    as unsafe fn(*mut __dtor_208a___destroy_Lambda, *mut __base_1_022d),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_b504
                    as unsafe fn(*mut __dtor_208a___destroy_Lambda, *mut __base_1_022d),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_add2___fmatrix: rt::Const<__Cr___farray_fn_2_4b293> =
    rt::Const::new(__Cr___farray_fn_2_4b293 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_fb90
                    as unsafe fn(*mut __dtor_37d9___destroy_Lambda, *mut __base_1_5b56),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_1d42
                    as unsafe fn(*mut __dtor_37d9___destroy_Lambda, *mut __base_1_5b56),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_ee18___fmatrix: rt::Const<__Cr___farray_fn_2_5a2ba> =
    rt::Const::new(__Cr___farray_fn_2_5a2ba {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_63e4
                    as unsafe fn(*mut __dtor_9a8d___destroy_Lambda, *mut __base_1_a0c7),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_4fd3
                    as unsafe fn(*mut __dtor_9a8d___destroy_Lambda, *mut __base_1_a0c7),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_cfbc___fmatrix: rt::Const<__Cr___farray_fn_2_74d38> =
    rt::Const::new(__Cr___farray_fn_2_74d38 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_d4b9
                    as unsafe fn(*mut __dtor_18ac___destroy_Lambda, *mut __base_1_d2eb),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_d894
                    as unsafe fn(*mut __dtor_18ac___destroy_Lambda, *mut __base_1_d2eb),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_d43a___fmatrix: rt::Const<__Cr___farray_fn_2_326ac> =
    rt::Const::new(__Cr___farray_fn_2_326ac {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_4a11
                    as unsafe fn(*mut __dtor_2379___destroy_Lambda, *mut __base_1_09c9),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_3c1b
                    as unsafe fn(*mut __dtor_2379___destroy_Lambda, *mut __base_1_09c9),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_cc0b___fmatrix: rt::Const<__Cr___farray_fn_2_bfe84> =
    rt::Const::new(__Cr___farray_fn_2_bfe84 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_3189
                    as unsafe fn(*mut __dtor_f6d5___destroy_Lambda, *mut __base_1_3fdb),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_d417
                    as unsafe fn(*mut __dtor_f6d5___destroy_Lambda, *mut __base_1_3fdb),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_f936___fmatrix: rt::Const<__Cr___farray_fn_2_2b30f> =
    rt::Const::new(__Cr___farray_fn_2_2b30f {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_2059
                    as unsafe fn(*mut __dtor_9234___destroy_Lambda, *mut __base_1_556e),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_3f9d
                    as unsafe fn(*mut __dtor_9234___destroy_Lambda, *mut __base_1_556e),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_c24f___fmatrix: rt::Const<__Cr___farray_fn_2_499a3> =
    rt::Const::new(__Cr___farray_fn_2_499a3 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_da0e
                    as unsafe fn(*mut __dtor_8d8c___destroy_Lambda, *mut __base_1_ffd6),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_3869
                    as unsafe fn(*mut __dtor_8d8c___destroy_Lambda, *mut __base_1_ffd6),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_772c___fmatrix: rt::Const<__Cr___farray_fn_2_22a14> =
    rt::Const::new(__Cr___farray_fn_2_22a14 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_acd6
                    as unsafe fn(*mut __dtor_92ab___destroy_Lambda, *mut __base_1_bb6b),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_d993
                    as unsafe fn(*mut __dtor_92ab___destroy_Lambda, *mut __base_1_bb6b),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_64f1___fmatrix: rt::Const<__Cr___farray_fn_2_79d45> =
    rt::Const::new(__Cr___farray_fn_2_79d45 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_5ae9
                    as unsafe fn(*mut __dtor_fdb0___destroy_Lambda, *mut __base_1_c10e),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_2a5f
                    as unsafe fn(*mut __dtor_fdb0___destroy_Lambda, *mut __base_1_c10e),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_4822___fmatrix: rt::Const<__Cr___farray_fn_2_e7153> =
    rt::Const::new(__Cr___farray_fn_2_e7153 {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_9c8f
                    as unsafe fn(*mut __dtor_e400___destroy_Lambda, *mut __base_1_35f7),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_203f
                    as unsafe fn(*mut __dtor_e400___destroy_Lambda, *mut __base_1_35f7),
            ),
        ],
    });

pub static __base___visit_alt_Lambda_f239___fmatrix: rt::Const<__Cr___farray_fn_2_132ec> =
    rt::Const::new(__Cr___farray_fn_2_132ec {
        __buf_: [
            Some(
                __base___dispatcher_0::__dispatch_Lambda_ref_d956
                    as unsafe fn(*mut __dtor_217f___destroy_Lambda, *mut __base_1_Ok__string_Err__TemporalError),
            ),
            Some(
                __base___dispatcher_1::__dispatch_Lambda_ref_4e58
                    as unsafe fn(*mut __dtor_217f___destroy_Lambda, *mut __base_1_Ok__string_Err__TemporalError),
            ),
        ],
    });

impl __visitation___base {
    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_0ea54(
        __elem: *const Option<
            unsafe fn(*mut __dtor_217f___destroy_Lambda, *mut __base_1_Ok__string_Err__TemporalError),
        >,
    ) -> *const Option<unsafe fn(*mut __dtor_217f___destroy_Lambda, *mut __base_1_Ok__string_Err__TemporalError)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_e543f(
        __elem: *const Option<unsafe fn(*mut __dtor_e400___destroy_Lambda, *mut __base_1_35f7)>,
    ) -> *const Option<unsafe fn(*mut __dtor_e400___destroy_Lambda, *mut __base_1_35f7)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_e7ccb(
        __elem: *const Option<unsafe fn(*mut __dtor_9a8d___destroy_Lambda, *mut __base_1_a0c7)>,
    ) -> *const Option<unsafe fn(*mut __dtor_9a8d___destroy_Lambda, *mut __base_1_a0c7)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_68640(
        __elem: *const Option<unsafe fn(*mut __dtor_7ffd___destroy_Lambda, *mut __base_1_6b92)>,
    ) -> *const Option<unsafe fn(*mut __dtor_7ffd___destroy_Lambda, *mut __base_1_6b92)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_797e7(
        __elem: *const Option<unsafe fn(*mut __dtor_8d8c___destroy_Lambda, *mut __base_1_ffd6)>,
    ) -> *const Option<unsafe fn(*mut __dtor_8d8c___destroy_Lambda, *mut __base_1_ffd6)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_f063b(
        __elem: *const Option<unsafe fn(*mut __dtor_f6d5___destroy_Lambda, *mut __base_1_3fdb)>,
    ) -> *const Option<unsafe fn(*mut __dtor_f6d5___destroy_Lambda, *mut __base_1_3fdb)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_afba1(
        __elem: *const Option<unsafe fn(*mut __dtor_2379___destroy_Lambda, *mut __base_1_09c9)>,
    ) -> *const Option<unsafe fn(*mut __dtor_2379___destroy_Lambda, *mut __base_1_09c9)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_9ea43(
        __elem: *const Option<unsafe fn(*mut __dtor_fdb0___destroy_Lambda, *mut __base_1_c10e)>,
    ) -> *const Option<unsafe fn(*mut __dtor_fdb0___destroy_Lambda, *mut __base_1_c10e)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_fbbca(
        __elem: *const Option<unsafe fn(*mut __dtor_18ac___destroy_Lambda, *mut __base_1_d2eb)>,
    ) -> *const Option<unsafe fn(*mut __dtor_18ac___destroy_Lambda, *mut __base_1_d2eb)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_c017e(
        __elem: *const Option<unsafe fn(*mut __dtor_5192___destroy_Lambda, *mut __base_1_bf79)>,
    ) -> *const Option<unsafe fn(*mut __dtor_5192___destroy_Lambda, *mut __base_1_bf79)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_1f341(
        __elem: *const Option<unsafe fn(*mut __dtor_92ab___destroy_Lambda, *mut __base_1_bb6b)>,
    ) -> *const Option<unsafe fn(*mut __dtor_92ab___destroy_Lambda, *mut __base_1_bb6b)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_51e0d(
        __elem: *const Option<unsafe fn(*mut __dtor_208a___destroy_Lambda, *mut __base_1_022d)>,
    ) -> *const Option<unsafe fn(*mut __dtor_208a___destroy_Lambda, *mut __base_1_022d)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_d7f90(
        __elem: *const Option<unsafe fn(*mut __dtor_9234___destroy_Lambda, *mut __base_1_556e)>,
    ) -> *const Option<unsafe fn(*mut __dtor_9234___destroy_Lambda, *mut __base_1_556e)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_fn_ref_520_d59b5(
        __elem: *const Option<unsafe fn(*mut __dtor_37d9___destroy_Lambda, *mut __base_1_5b56)>,
    ) -> *const Option<unsafe fn(*mut __dtor_37d9___destroy_Lambda, *mut __base_1_5b56)> {
        __elem
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_892f3(
        __elems: *const __Cr___farray_fn_2_132ec,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_217f___destroy_Lambda, *mut __base_1_Ok__string_Err__TemporalError)> {
        Self::__visitation___at_fn_fn_ref_520_0ea54(__Cr___farray_fn_2_132ec::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_d17a0(
        __elems: *const __Cr___farray_fn_2_e7153,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_e400___destroy_Lambda, *mut __base_1_35f7)> {
        Self::__visitation___at_fn_fn_ref_520_e543f(__Cr___farray_fn_2_e7153::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_b91a2(
        __elems: *const __Cr___farray_fn_2_5a2ba,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_9a8d___destroy_Lambda, *mut __base_1_a0c7)> {
        Self::__visitation___at_fn_fn_ref_520_e7ccb(__Cr___farray_fn_2_5a2ba::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_55f4e(
        __elems: *const __Cr___farray_fn_2_ba7f4,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_7ffd___destroy_Lambda, *mut __base_1_6b92)> {
        Self::__visitation___at_fn_fn_ref_520_68640(__Cr___farray_fn_2_ba7f4::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_24982(
        __elems: *const __Cr___farray_fn_2_499a3,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_8d8c___destroy_Lambda, *mut __base_1_ffd6)> {
        Self::__visitation___at_fn_fn_ref_520_797e7(__Cr___farray_fn_2_499a3::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_d3973(
        __elems: *const __Cr___farray_fn_2_bfe84,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_f6d5___destroy_Lambda, *mut __base_1_3fdb)> {
        Self::__visitation___at_fn_fn_ref_520_f063b(__Cr___farray_fn_2_bfe84::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_e80ec(
        __elems: *const __Cr___farray_fn_2_326ac,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_2379___destroy_Lambda, *mut __base_1_09c9)> {
        Self::__visitation___at_fn_fn_ref_520_afba1(__Cr___farray_fn_2_326ac::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_7b862(
        __elems: *const __Cr___farray_fn_2_79d45,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_fdb0___destroy_Lambda, *mut __base_1_c10e)> {
        Self::__visitation___at_fn_fn_ref_520_9ea43(__Cr___farray_fn_2_79d45::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_60de1(
        __elems: *const __Cr___farray_fn_2_74d38,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_18ac___destroy_Lambda, *mut __base_1_d2eb)> {
        Self::__visitation___at_fn_fn_ref_520_fbbca(__Cr___farray_fn_2_74d38::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_10d84(
        __elems: *const __Cr___farray_fn_2_a7292,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_5192___destroy_Lambda, *mut __base_1_bf79)> {
        Self::__visitation___at_fn_fn_ref_520_c017e(__Cr___farray_fn_2_a7292::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_46bce(
        __elems: *const __Cr___farray_fn_2_22a14,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_92ab___destroy_Lambda, *mut __base_1_bb6b)> {
        Self::__visitation___at_fn_fn_ref_520_1f341(__Cr___farray_fn_2_22a14::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_e0b7f(
        __elems: *const __Cr___farray_fn_2_ff6e6,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_208a___destroy_Lambda, *mut __base_1_022d)> {
        Self::__visitation___at_fn_fn_ref_520_51e0d(__Cr___farray_fn_2_ff6e6::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_79d53(
        __elems: *const __Cr___farray_fn_2_2b30f,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_9234___destroy_Lambda, *mut __base_1_556e)> {
        Self::__visitation___at_fn_fn_ref_520_d7f90(__Cr___farray_fn_2_2b30f::op_index(__elems, __index))
    }

    #[inline]
    pub unsafe fn __visitation___at_fn_2___farray_fn_2_ref_usize_526_2581d(
        __elems: *const __Cr___farray_fn_2_4b293,
        __index: usize,
    ) -> *const Option<unsafe fn(*mut __dtor_37d9___destroy_Lambda, *mut __base_1_5b56)> {
        Self::__visitation___at_fn_fn_ref_520_d59b5(__Cr___farray_fn_2_4b293::op_index(__elems, __index))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base___dispatcher_0_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base___dispatcher_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base___dispatcher_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base___dispatcher_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base___dispatcher_2_2 {
    pub _empty: u8,
}

impl __base___dispatcher_0_0 {
    #[inline]
    pub unsafe fn __dispatch_6709(
        __f: *mut __variant___value_visitor___convert_to_bool_equal_to,
        __vs: *const __base_0_monostate_f173,
        __vs_3: *const __base_0_monostate_f173,
    ) -> bool {
        __invoke_1f66(__f, *__access___base::__get_alt_0_fed7(__vs), *__access___base::__get_alt_0_fed7(__vs_3))
    }
}

impl __base___dispatcher_0 {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d956(
        __f: *mut __dtor_217f___destroy_Lambda,
        __vs: *mut __base_1_Ok__string_Err__TemporalError,
    ) {
        __invoke_Lambda___alt_0_Ok__string_ref(__f, __access___base::__get_alt_0_4e4b(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_9c8f(__f: *mut __dtor_e400___destroy_Lambda, __vs: *mut __base_1_35f7) {
        __invoke_Lambda_c04e(__f, __access___base::__get_alt_0_1dcf(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_63e4(__f: *mut __dtor_9a8d___destroy_Lambda, __vs: *mut __base_1_a0c7) {
        __invoke_Lambda_c9f1(__f, __access___base::__get_alt_0_3cba(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1695(__f: *mut __dtor_7ffd___destroy_Lambda, __vs: *mut __base_1_6b92) {
        __invoke_Lambda_b927(__f, __access___base::__get_alt_0_7b6b(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_da0e(__f: *mut __dtor_8d8c___destroy_Lambda, __vs: *mut __base_1_ffd6) {
        __invoke_Lambda_9975(__f, __access___base::__get_alt_0_f1f6(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3189(__f: *mut __dtor_f6d5___destroy_Lambda, __vs: *mut __base_1_3fdb) {
        __invoke_Lambda_c81c(__f, __access___base::__get_alt_0_7695(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_4a11(__f: *mut __dtor_2379___destroy_Lambda, __vs: *mut __base_1_09c9) {
        __invoke_Lambda_afae(__f, __access___base::__get_alt_0_3931(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_5ae9(__f: *mut __dtor_fdb0___destroy_Lambda, __vs: *mut __base_1_c10e) {
        __invoke_Lambda_dcd6(__f, __access___base::__get_alt_0_56fa(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d4b9(__f: *mut __dtor_18ac___destroy_Lambda, __vs: *mut __base_1_d2eb) {
        __invoke_Lambda_9c53(__f, __access___base::__get_alt_0_bd11(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_4f64(__f: *mut __dtor_5192___destroy_Lambda, __vs: *mut __base_1_bf79) {
        __invoke_Lambda_124f(__f, __access___base::__get_alt_0_bd2e(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_acd6(__f: *mut __dtor_92ab___destroy_Lambda, __vs: *mut __base_1_bb6b) {
        __invoke_Lambda_0642(__f, __access___base::__get_alt_0_9db7(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_cc55(__f: *mut __dtor_208a___destroy_Lambda, __vs: *mut __base_1_022d) {
        __invoke_Lambda_85ed(__f, __access___base::__get_alt_0_d484(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_2059(__f: *mut __dtor_9234___destroy_Lambda, __vs: *mut __base_1_556e) {
        __invoke_Lambda_764b(__f, __access___base::__get_alt_0_3bb9(__vs));
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_fb90(__f: *mut __dtor_37d9___destroy_Lambda, __vs: *mut __base_1_5b56) {
        __invoke_Lambda_cb09(__f, __access___base::__get_alt_0_e85e(__vs));
    }
}

impl __base___dispatcher_1_1 {
    #[inline]
    pub unsafe fn __dispatch_83b7(
        __f: *mut __variant___value_visitor___convert_to_bool_equal_to,
        __vs: *const __base_0_monostate_f173,
        __vs_3: *const __base_0_monostate_f173,
    ) -> bool {
        __invoke_e0ed(__f, *__access___base::__get_alt_1_2908(__vs), *__access___base::__get_alt_1_2908(__vs_3))
    }
}

impl __base___dispatcher_1 {
    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_4e58(
        __f: *mut __dtor_217f___destroy_Lambda,
        __vs: *mut __base_1_Ok__string_Err__TemporalError,
    ) {
    }

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_203f(__f: *mut __dtor_e400___destroy_Lambda, __vs: *mut __base_1_35f7) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_4fd3(__f: *mut __dtor_9a8d___destroy_Lambda, __vs: *mut __base_1_a0c7) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_35a8(__f: *mut __dtor_7ffd___destroy_Lambda, __vs: *mut __base_1_6b92) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3869(__f: *mut __dtor_8d8c___destroy_Lambda, __vs: *mut __base_1_ffd6) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d417(__f: *mut __dtor_f6d5___destroy_Lambda, __vs: *mut __base_1_3fdb) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3c1b(__f: *mut __dtor_2379___destroy_Lambda, __vs: *mut __base_1_09c9) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_2a5f(__f: *mut __dtor_fdb0___destroy_Lambda, __vs: *mut __base_1_c10e) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d894(__f: *mut __dtor_18ac___destroy_Lambda, __vs: *mut __base_1_d2eb) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_7778(__f: *mut __dtor_5192___destroy_Lambda, __vs: *mut __base_1_bf79) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_d993(__f: *mut __dtor_92ab___destroy_Lambda, __vs: *mut __base_1_bb6b) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_b504(__f: *mut __dtor_208a___destroy_Lambda, __vs: *mut __base_1_022d) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_3f9d(__f: *mut __dtor_9234___destroy_Lambda, __vs: *mut __base_1_556e) {}

    #[inline]
    pub unsafe fn __dispatch_Lambda_ref_1d42(__f: *mut __dtor_37d9___destroy_Lambda, __vs: *mut __base_1_5b56) {}
}

impl __base___dispatcher_2_2 {
    #[inline]
    pub unsafe fn __dispatch_d251(
        __f: *mut __variant___value_visitor___convert_to_bool_equal_to,
        __vs: *const __base_0_monostate_f173,
        __vs_3: *const __base_0_monostate_f173,
    ) -> bool {
        __invoke_c78e(__f, *__access___base::__get_alt_2_2e74(__vs), *__access___base::__get_alt_2_2e74(__vs_3))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __visitation___variant {
    pub _empty: u8,
}

impl __visitation___variant {
    #[inline]
    pub unsafe fn __visit_alt_at_b2b4(
        __index: usize,
        __visitor: *mut __variant___value_visitor___convert_to_bool_equal_to,
        __vs: *const variant_monostate_1e5d,
        __vs_4: *const variant_monostate_1e5d,
    ) -> bool {
        __visitation___base::__visit_alt_at_9e26(
            __index,
            __visitor,
            &raw const (*__vs).__impl_,
            &raw const (*__vs_4).__impl_,
        )
    }

    #[inline]
    pub unsafe fn __visit_value_at_c3aa(
        __index: usize,
        __visitor: *mut __convert_to_bool_equal_to,
        __vs: *const variant_monostate_1e5d,
        __vs_4: *const variant_monostate_1e5d,
    ) -> bool {
        Self::__visit_alt_at_b2b4(
            __index,
            &mut Self::__make_value_visitor___convert_to_bool_equal_to(__visitor),
            __vs,
            __vs_4,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant___value_visitor___convert_to_bool_equal_to {
    pub __visitor: *mut __convert_to_bool_equal_to,
}

impl __variant___value_visitor___convert_to_bool_equal_to {
    #[inline]
    pub unsafe fn call_b1eb(this: *const Self, __alts: __alt_0_monostate, __alts_2: __alt_0_monostate) -> bool {
        __invoke_d52c(*(*this).__visitor, __alts.__value, __alts_2.__value)
    }

    #[inline]
    pub unsafe fn call_2ac3(
        this: *const Self,
        __alts: __alt_1_CompareOperationHint,
        __alts_2: __alt_1_CompareOperationHint,
    ) -> bool {
        __invoke_b750(*(*this).__visitor, __alts.__value, __alts_2.__value)
    }

    #[inline]
    pub unsafe fn call_aaba(
        this: *const Self,
        __alts: __alt_2_BinaryOperationHint,
        __alts_2: __alt_2_BinaryOperationHint,
    ) -> bool {
        __invoke_cfae(*(*this).__visitor, __alts.__value, __alts_2.__value)
    }
}

impl __visitation___variant {
    #[inline]
    pub unsafe fn __make_value_visitor___convert_to_bool_equal_to(
        __visitor: *mut __convert_to_bool_equal_to,
    ) -> __variant___value_visitor___convert_to_bool_equal_to {
        __variant___value_visitor___convert_to_bool_equal_to { __visitor }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_i32 {
    pub __value: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_monostate {
    pub __value: monostate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__bool {
    pub __value: Ok__bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__f64 {
    pub __value: Ok__f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__isize {
    pub __value: Ok__isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__i8 {
    pub __value: Ok__i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__string {
    pub __value: Ok__string,
}

impl __alt_0_Ok__string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__string::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__unique_ptr_Duration {
    pub __value: Ok__unique_ptr_Duration,
}

impl __alt_0_Ok__unique_ptr_Duration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__unique_ptr_Duration::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__unique_ptr_Instant {
    pub __value: Ok__unique_ptr_Instant,
}

impl __alt_0_Ok__unique_ptr_Instant {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__unique_ptr_Instant::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__unique_ptr_ParsedDate {
    pub __value: Ok__unique_ptr_ParsedDate,
}

impl __alt_0_Ok__unique_ptr_ParsedDate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__unique_ptr_ParsedDate::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__unique_ptr_ParsedDateTime {
    pub __value: Ok__unique_ptr_ParsedDateTime,
}

impl __alt_0_Ok__unique_ptr_ParsedDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__unique_ptr_ParsedDateTime::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_cfa0 {
    pub __value: Ok__unique_ptr_ParsedZonedDateTime,
}

impl __alt_0_cfa0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__unique_ptr_ParsedZonedDateTime::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__unique_ptr_PlainDate {
    pub __value: Ok__unique_ptr_PlainDate,
}

impl __alt_0_Ok__unique_ptr_PlainDate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__unique_ptr_PlainDate::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__unique_ptr_PlainDateTime {
    pub __value: Ok__unique_ptr_PlainDateTime,
}

impl __alt_0_Ok__unique_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__unique_ptr_PlainDateTime::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__unique_ptr_PlainMonthDay {
    pub __value: Ok__unique_ptr_PlainMonthDay,
}

impl __alt_0_Ok__unique_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__unique_ptr_PlainMonthDay::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__unique_ptr_PlainTime {
    pub __value: Ok__unique_ptr_PlainTime,
}

impl __alt_0_Ok__unique_ptr_PlainTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__unique_ptr_PlainTime::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__unique_ptr_PlainYearMonth {
    pub __value: Ok__unique_ptr_PlainYearMonth,
}

impl __alt_0_Ok__unique_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__unique_ptr_PlainYearMonth::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__unique_ptr_Provider {
    pub __value: Ok__unique_ptr_Provider,
}

impl __alt_0_Ok__unique_ptr_Provider {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__unique_ptr_Provider::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__unique_ptr_ZonedDateTime {
    pub __value: Ok__unique_ptr_ZonedDateTime,
}

impl __alt_0_Ok__unique_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__unique_ptr_ZonedDateTime::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__OwnedRelativeTo {
    pub __value: Ok__OwnedRelativeTo,
}

impl __alt_0_Ok__OwnedRelativeTo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Ok__OwnedRelativeTo::dtor(&raw mut (*this).__value); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Ok__TimeZone {
    pub __value: Ok__TimeZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Local_WasmModuleObject {
    pub __value: Local_WasmModuleObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_HistogramUpdate {
    pub __value: DelayedCounterUpdates_HistogramUpdate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_PageIterator {
    pub __value: PageIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_Zone_ptr {
    pub __value: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_0_Wildcard_9161b {
    pub __value: OptionMatch_Assumption_Wildcard,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_0_Wildcard_10f52 {
    pub __value: detail_OptionMatch_Kind_Wildcard_456e1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_0_Wildcard_02869 {
    pub __value: OptionMatch_RegisterRepresentation_Wildcard,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_0_Wildcard_20b9e {
    pub __value: detail_OptionMatch_Kind_Wildcard_b3c1e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_0_Wildcard_58f83 {
    pub __value: OptionMatch_WordRepresentation_Wildcard,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_0_Wildcard_d8dbc {
    pub __value: ValueMatch_Float32_1_Wildcard,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_0_Wildcard_7e290 {
    pub __value: ValueMatch_Word_0_Wildcard,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_0_Wildcard_64044 {
    pub __value: ValueMatch_Word32_1_Wildcard,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_0_Wildcard_5cfc1 {
    pub __value: ValueMatch_Word64_1_Wildcard,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_0_WasmValue {
    pub __value: WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_pair_Register_ValueKind {
    pub __value: pair_Register_ValueKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_Err__monostate {
    pub __value: Err__monostate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_Err__TemporalError {
    pub __value: Err__TemporalError,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_Local_Value {
    pub __value: Local_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_AccountingAllocator_ptr {
    pub __value: *mut AccountingAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_CompareOperationHint {
    pub __value: CompareOperationHint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_TimedHistogramUpdate {
    pub __value: DelayedCounterUpdates_TimedHistogramUpdate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_MessageTemplate {
    pub __value: MessageTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_LargePageIterator {
    pub __value: LargePageIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_Assumption {
    pub __value: ChangeOp_Assumption,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_1_Kind_75262 {
    pub __value: ChangeOp_Kind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_OpIndex {
    pub __value: OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_RegisterRepresentation {
    pub __value: RegisterRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_1_Kind_ce9c4 {
    pub __value: WordBinopOp_Kind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_1_WordRepresentation {
    pub __value: WordRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_BinaryOperationHint {
    pub __value: BinaryOperationHint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_StatsCounterUpdate {
    pub __value: DelayedCounterUpdates_StatsCounterUpdate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_Assumption_ptr {
    pub __value: *mut ChangeOp_Assumption,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_2_Kind_ptr_464db {
    pub __value: *mut ChangeOp_Kind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_OpIndex_ptr {
    pub __value: *mut OpIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_RegisterRepresentation_ptr {
    pub __value: *mut RegisterRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___alt_2_Kind_ptr_ceb51 {
    pub __value: *mut WordBinopOp_Kind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_2_WordRepresentation_ptr {
    pub __value: *mut WordRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_3_f32 {
    pub __value: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_3_u32 {
    pub __value: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alt_3_usize {
    pub __value: usize,
}

impl __alt_0_i32 {
    #[inline]
    pub unsafe fn new_i32(p1: in_place_t, __args: i32) -> Self { Self { __value: __args } }
}

impl __alt_0_monostate {
    #[inline]
    pub unsafe fn new_monostate(p1: in_place_t, __args: monostate) -> Self { Self { __value: __args } }
}

impl __alt_0_Ok__bool {
    #[inline]
    pub unsafe fn new_Ok__bool(p1: in_place_t, __args: Ok__bool) -> Self { Self { __value: __args } }
}

impl __alt_0_Ok__f64 {
    #[inline]
    pub unsafe fn new_Ok__f64(p1: in_place_t, __args: Ok__f64) -> Self { Self { __value: __args } }
}

impl __alt_0_Ok__isize {
    #[inline]
    pub unsafe fn new_Ok__isize(p1: in_place_t, __args: Ok__isize) -> Self { Self { __value: __args } }
}

impl __alt_0_Ok__i8 {
    #[inline]
    pub unsafe fn new_Ok__i8(p1: in_place_t, __args: Ok__i8) -> Self { Self { __value: __args } }
}

impl __alt_0_Ok__string {
    #[inline]
    pub unsafe fn ctor_Ok__string(this: *mut Self, p1: in_place_t, __args: *mut Ok__string) {
        Ok__string::ctor_Ok__string_ref(&raw mut (*this).__value, __args);
    }
}

impl __alt_0_Ok__unique_ptr_Duration {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Duration(p1: in_place_t, __args: *mut Ok__unique_ptr_Duration) -> Self {
        Self { __value: Ok__unique_ptr_Duration::new_Ok__unique_ptr_Duration_ref(__args) }
    }
}

impl __alt_0_Ok__unique_ptr_Instant {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Instant(p1: in_place_t, __args: *mut Ok__unique_ptr_Instant) -> Self {
        Self { __value: Ok__unique_ptr_Instant::new_Ok__unique_ptr_Instant_ref(__args) }
    }
}

impl __alt_0_Ok__unique_ptr_ParsedDate {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ParsedDate(p1: in_place_t, __args: *mut Ok__unique_ptr_ParsedDate) -> Self {
        Self { __value: Ok__unique_ptr_ParsedDate::new_Ok__unique_ptr_ParsedDate_ref(__args) }
    }
}

impl __alt_0_Ok__unique_ptr_ParsedDateTime {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ParsedDateTime(
        p1: in_place_t,
        __args: *mut Ok__unique_ptr_ParsedDateTime,
    ) -> Self {
        Self { __value: Ok__unique_ptr_ParsedDateTime::new_Ok__unique_ptr_ParsedDateTime_ref(__args) }
    }
}

impl __alt_0_cfa0 {
    #[inline]
    pub unsafe fn new_29d7(p1: in_place_t, __args: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        Self { __value: Ok__unique_ptr_ParsedZonedDateTime::new_Ok__unique_ptr_ParsedZonedDateTime_ref(__args) }
    }
}

impl __alt_0_Ok__unique_ptr_PlainDate {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainDate(p1: in_place_t, __args: *mut Ok__unique_ptr_PlainDate) -> Self {
        Self { __value: Ok__unique_ptr_PlainDate::new_Ok__unique_ptr_PlainDate_ref(__args) }
    }
}

impl __alt_0_Ok__unique_ptr_PlainDateTime {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainDateTime(p1: in_place_t, __args: *mut Ok__unique_ptr_PlainDateTime) -> Self {
        Self { __value: Ok__unique_ptr_PlainDateTime::new_Ok__unique_ptr_PlainDateTime_ref(__args) }
    }
}

impl __alt_0_Ok__unique_ptr_PlainMonthDay {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainMonthDay(p1: in_place_t, __args: *mut Ok__unique_ptr_PlainMonthDay) -> Self {
        Self { __value: Ok__unique_ptr_PlainMonthDay::new_Ok__unique_ptr_PlainMonthDay_ref(__args) }
    }
}

impl __alt_0_Ok__unique_ptr_PlainTime {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainTime(p1: in_place_t, __args: *mut Ok__unique_ptr_PlainTime) -> Self {
        Self { __value: Ok__unique_ptr_PlainTime::new_Ok__unique_ptr_PlainTime_ref(__args) }
    }
}

impl __alt_0_Ok__unique_ptr_PlainYearMonth {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainYearMonth(
        p1: in_place_t,
        __args: *mut Ok__unique_ptr_PlainYearMonth,
    ) -> Self {
        Self { __value: Ok__unique_ptr_PlainYearMonth::new_Ok__unique_ptr_PlainYearMonth_ref(__args) }
    }
}

impl __alt_0_Ok__unique_ptr_Provider {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Provider(p1: in_place_t, __args: *mut Ok__unique_ptr_Provider) -> Self {
        Self { __value: Ok__unique_ptr_Provider::new_Ok__unique_ptr_Provider_ref(__args) }
    }
}

impl __alt_0_Ok__unique_ptr_ZonedDateTime {
    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ZonedDateTime(p1: in_place_t, __args: *mut Ok__unique_ptr_ZonedDateTime) -> Self {
        Self { __value: Ok__unique_ptr_ZonedDateTime::new_Ok__unique_ptr_ZonedDateTime_ref(__args) }
    }
}

impl __alt_0_Ok__OwnedRelativeTo {
    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo(p1: in_place_t, __args: *mut Ok__OwnedRelativeTo) -> Self {
        Self { __value: Ok__OwnedRelativeTo::new_Ok__OwnedRelativeTo_ref(__args) }
    }
}

impl __alt_0_Ok__TimeZone {
    #[inline]
    pub unsafe fn new_Ok__TimeZone(p1: in_place_t, __args: *mut Ok__TimeZone) -> Self { Self { __value: *__args } }
}

impl __alt_0_Local_WasmModuleObject {
    #[inline]
    pub unsafe fn new_Local_WasmModuleObject(p1: in_place_t, __args: Local_WasmModuleObject) -> Self {
        Self { __value: __args }
    }
}

impl __alt_0_HistogramUpdate {
    #[inline]
    pub unsafe fn new_HistogramUpdate(p1: in_place_t, __args: *mut DelayedCounterUpdates_HistogramUpdate) -> Self {
        Self { __value: *__args }
    }
}

impl __alt_0_PageIterator {
    #[inline]
    pub unsafe fn new_PageIterator(p1: in_place_t, __args: PageIterator) -> Self { Self { __value: __args } }
}

impl __alt_0_Zone_ptr {
    #[inline]
    pub unsafe fn new_Zone_ptr_ref(p1: in_place_t, __args: *mut Zone) -> Self { Self { __value: __args } }

    #[inline]
    pub unsafe fn new_Zone_ptr(p1: in_place_t, __args: *mut Zone) -> Self { Self { __value: __args } }
}

impl __variant_detail___alt_0_Wildcard_9161b {
    #[inline]
    pub unsafe fn new_Wildcard(p1: in_place_t, __args: OptionMatch_Assumption_Wildcard) -> Self {
        Self { __value: __args }
    }
}

impl __variant_detail___alt_0_Wildcard_20b9e {
    #[inline]
    pub unsafe fn new_Wildcard(p1: in_place_t, __args: detail_OptionMatch_Kind_Wildcard_b3c1e) -> Self {
        Self { __value: __args }
    }
}

impl __variant_detail___alt_0_Wildcard_58f83 {
    #[inline]
    pub unsafe fn new_Wildcard(p1: in_place_t, __args: OptionMatch_WordRepresentation_Wildcard) -> Self {
        Self { __value: __args }
    }
}

impl __alt_0_WasmValue {
    #[inline]
    pub unsafe fn new(p1: in_place_t) -> Self { Self { __value: WasmValue::new() } }

    #[inline]
    pub unsafe fn new_WasmValue(p1: in_place_t, __args: *mut WasmValue) -> Self { Self { __value: *__args } }
}

impl __alt_1_pair_Register_ValueKind {
    #[inline]
    pub unsafe fn new_pair_Register_ValueKind(p1: in_place_t, __args: pair_Register_ValueKind) -> Self {
        Self { __value: __args }
    }
}

impl __alt_1_Err__monostate {
    #[inline]
    pub unsafe fn new_Err__monostate(p1: in_place_t, __args: Err__monostate) -> Self { Self { __value: __args } }
}

impl __alt_1_Err__TemporalError {
    #[inline]
    pub unsafe fn new_Err__TemporalError(p1: in_place_t, __args: *mut Err__TemporalError) -> Self {
        Self { __value: *__args }
    }
}

impl __alt_1_Local_Value {
    #[inline]
    pub unsafe fn new_Local_Value(p1: in_place_t, __args: Local_Value) -> Self { Self { __value: __args } }
}

impl __alt_1_AccountingAllocator_ptr {
    #[inline]
    pub unsafe fn new_AccountingAllocator_ptr(p1: in_place_t, __args: *mut AccountingAllocator) -> Self {
        Self { __value: __args }
    }
}

impl __alt_1_CompareOperationHint {
    #[inline]
    pub unsafe fn new_CompareOperationHint_ref(p1: in_place_t, __args: CompareOperationHint) -> Self {
        Self { __value: __args }
    }
}

impl __alt_1_TimedHistogramUpdate {
    #[inline]
    pub unsafe fn new_TimedHistogramUpdate(
        p1: in_place_t,
        __args: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { __value: *__args }
    }
}

impl __alt_1_MessageTemplate {
    #[inline]
    pub unsafe fn new_MessageTemplate(p1: in_place_t, __args: MessageTemplate) -> Self { Self { __value: __args } }
}

impl __alt_1_LargePageIterator {
    #[inline]
    pub unsafe fn new_LargePageIterator(p1: in_place_t, __args: LargePageIterator) -> Self { Self { __value: __args } }
}

impl __variant_detail___alt_1_Kind_75262 {
    #[inline]
    pub unsafe fn new_Kind_ref(p1: in_place_t, __args: ChangeOp_Kind) -> Self { Self { __value: __args } }
}

impl __alt_1_RegisterRepresentation {
    #[inline]
    pub unsafe fn new_RegisterRepresentation_ref(p1: in_place_t, __args: RegisterRepresentation) -> Self {
        Self { __value: __args }
    }
}

impl __variant_detail___alt_1_Kind_ce9c4 {
    #[inline]
    pub unsafe fn new_Kind_ref(p1: in_place_t, __args: WordBinopOp_Kind) -> Self { Self { __value: __args } }
}

impl __alt_1_WordRepresentation {
    #[inline]
    pub unsafe fn new_WordRepresentation_ref(p1: in_place_t, __args: WordRepresentation) -> Self {
        Self { __value: __args }
    }
}

impl __alt_2_BinaryOperationHint {
    #[inline]
    pub unsafe fn new_BinaryOperationHint_ref(p1: in_place_t, __args: BinaryOperationHint) -> Self {
        Self { __value: __args }
    }
}

impl __alt_2_StatsCounterUpdate {
    #[inline]
    pub unsafe fn new_StatsCounterUpdate(
        p1: in_place_t,
        __args: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { __value: *__args }
    }
}

impl __alt_2_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_V_Float32_ptr_ref(p1: in_place_t, __args: *mut V_Float32) -> Self {
        Self { __value: __args as *mut OpIndex }
    }

    #[inline]
    pub unsafe fn new_V_Word_ptr_ref(p1: in_place_t, __args: *mut V_Word) -> Self {
        Self { __value: __args as *mut OpIndex }
    }

    #[inline]
    pub unsafe fn new_V_Word32_ptr_ref(p1: in_place_t, __args: *mut V_Word32) -> Self {
        Self { __value: __args as *mut OpIndex }
    }

    #[inline]
    pub unsafe fn new_V_Word64_ptr_ref(p1: in_place_t, __args: *mut V_Word64) -> Self {
        Self { __value: __args as *mut OpIndex }
    }
}

impl __variant_detail___alt_2_Kind_ptr_ceb51 {
    #[inline]
    pub unsafe fn new_Kind_ptr_ref(p1: in_place_t, __args: *mut WordBinopOp_Kind) -> Self { Self { __value: __args } }
}

impl __alt_2_WordRepresentation_ptr {
    #[inline]
    pub unsafe fn new_WordRepresentation_ptr_ref(p1: in_place_t, __args: *mut WordRepresentation) -> Self {
        Self { __value: __args }
    }
}

impl __alt_3_u32 {
    #[inline]
    pub unsafe fn new_u32_ref(p1: in_place_t, __args: u32) -> Self { Self { __value: __args } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_i32_pair_Register_ValueKind {
    pub __head: __alt_0_i32,
}

impl __union_0_0_i32_pair_Register_ValueKind {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_pair_Register_ValueKind {
        &raw const *self as *mut __union_0_1_pair_Register_ValueKind
    }
}

impl __union_0_0_i32_pair_Register_ValueKind {
    #[inline]
    pub unsafe fn new_1_pair_Register_ValueKind(p1: in_place_index_t_1, __args: pair_Register_ValueKind) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_i32) };
        *this.__tail() = __union_0_1_pair_Register_ValueKind::new_pair_Register_ValueKind(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_i32(p1: in_place_index_t_0, __args: i32) -> Self {
        Self { __head: __alt_0_i32::new_i32(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_monostate_f731 {
    pub __dummy: i8,
}

impl __union_0_0_monostate_f731 {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_monostate { &raw const *self as *mut __alt_0_monostate }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_038a { &raw const *self as *mut __union_0_1_038a }
}

impl __union_0_0_monostate_f731 {
    #[inline]
    pub unsafe fn new_1_CompareOperationHint_ref(p1: in_place_index_t_1, __args: CompareOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__tail() = __union_0_1_038a::new_CompareOperationHint_ref(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_2_BinaryOperationHint_ref(p1: in_place_index_t_2, __args: BinaryOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__tail() = __union_0_1_038a::new_1_BinaryOperationHint_ref(in_place_index_1, __args);
        this
    }

    #[inline]
    pub unsafe fn new_monostate(p1: in_place_index_t_0, __args: monostate) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = __alt_0_monostate::new_monostate(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Ok__bool_Err__TemporalError {
    pub __tail: __union_0_1_Err__TemporalError,
}

impl __union_0_0_Ok__bool_Err__TemporalError {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__bool { &raw const *self as *mut __alt_0_Ok__bool }
}

impl __union_0_0_Ok__bool_Err__TemporalError {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __tail: __union_0_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_Ok__bool(p1: in_place_index_t_0, __args: Ok__bool) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_1_Err__TemporalError) };
        *this.__head() = __alt_0_Ok__bool::new_Ok__bool(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Ok__f64_Err__TemporalError {
    pub bytes: [u64; 4],
}

impl __union_0_0_Ok__f64_Err__TemporalError {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__f64 { &raw const *self as *mut __alt_0_Ok__f64 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_Err__TemporalError {
        &raw const *self as *mut __union_0_1_Err__TemporalError
    }
}

impl __union_0_0_Ok__f64_Err__TemporalError {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_0_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__f64(p1: in_place_index_t_0, __args: Ok__f64) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__f64::new_Ok__f64(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Ok__isize_Err__TemporalError {
    pub bytes: [u64; 4],
}

impl __union_0_0_Ok__isize_Err__TemporalError {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__isize { &raw const *self as *mut __alt_0_Ok__isize }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_Err__TemporalError {
        &raw const *self as *mut __union_0_1_Err__TemporalError
    }
}

impl __union_0_0_Ok__isize_Err__TemporalError {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_0_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__isize(p1: in_place_index_t_0, __args: Ok__isize) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__isize::new_Ok__isize(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Ok__i8_Err__TemporalError {
    pub __tail: __union_0_1_Err__TemporalError,
}

impl __union_0_0_Ok__i8_Err__TemporalError {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__i8 { &raw const *self as *mut __alt_0_Ok__i8 }
}

impl __union_0_0_Ok__i8_Err__TemporalError {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __tail: __union_0_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_Ok__i8(p1: in_place_index_t_0, __args: Ok__i8) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_1_Err__TemporalError) };
        *this.__head() = __alt_0_Ok__i8::new_Ok__i8(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Ok__TimeZone_d7b8 {
    pub __tail: __union_0_1_Err__TemporalError,
}

impl __union_0_0_Ok__TimeZone_d7b8 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__TimeZone { &raw const *self as *mut __alt_0_Ok__TimeZone }
}

impl __union_0_0_Ok__TimeZone_d7b8 {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __tail: __union_0_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_Ok__TimeZone(p1: in_place_index_t_0, __args: *mut Ok__TimeZone) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_1_Err__TemporalError) };
        *this.__head() = __alt_0_Ok__TimeZone::new_Ok__TimeZone(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_cb65 {
    pub __head: __alt_0_Local_WasmModuleObject,
}

impl __union_0_0_cb65 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_Local_Value { &raw const *self as *mut __union_0_1_Local_Value }
}

impl __union_0_0_cb65 {
    #[inline]
    pub unsafe fn new_1_Local_Value(p1: in_place_index_t_1, __args: Local_Value) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_Local_WasmModuleObject) };
        *this.__tail() = __union_0_1_Local_Value::new_Local_Value(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Local_WasmModuleObject(p1: in_place_index_t_0, __args: Local_WasmModuleObject) -> Self {
        Self { __head: __alt_0_Local_WasmModuleObject::new_Local_WasmModuleObject(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_078a {
    pub __tail: __union_0_1_b4ed,
}

impl __union_0_0_078a {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_HistogramUpdate { &raw const *self as *mut __alt_0_HistogramUpdate }
}

impl __union_0_0_078a {
    #[inline]
    pub unsafe fn new_1_TimedHistogramUpdate(
        p1: in_place_index_t_1,
        __args: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { __tail: __union_0_1_b4ed::new_TimedHistogramUpdate(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_2_StatsCounterUpdate(
        p1: in_place_index_t_2,
        __args: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { __tail: __union_0_1_b4ed::new_1_StatsCounterUpdate(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_HistogramUpdate(
        p1: in_place_index_t_0,
        __args: *mut DelayedCounterUpdates_HistogramUpdate,
    ) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_1_b4ed) };
        *this.__head() = __alt_0_HistogramUpdate::new_HistogramUpdate(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_PageIterator_22c9 {
    pub __head: __alt_0_PageIterator,
}

impl __union_0_0_PageIterator_22c9 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_LargePageIterator {
        &raw const *self as *mut __union_0_1_LargePageIterator
    }
}

impl __union_0_0_PageIterator_22c9 {
    #[inline]
    pub unsafe fn new_1_LargePageIterator(p1: in_place_index_t_1, __args: LargePageIterator) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_PageIterator) };
        *this.__tail() = __union_0_1_LargePageIterator::new_LargePageIterator(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_PageIterator(p1: in_place_index_t_0, __args: PageIterator) -> Self {
        Self { __head: __alt_0_PageIterator::new_PageIterator(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Zone_ptr_c1ff {
    pub __head: __alt_0_Zone_ptr,
}

impl __union_0_0_Zone_ptr_c1ff {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_AccountingAllocator_ptr {
        &raw const *self as *mut __union_0_1_AccountingAllocator_ptr
    }
}

impl __union_0_0_Zone_ptr_c1ff {
    #[inline]
    pub unsafe fn new_1_AccountingAllocator_ptr(p1: in_place_index_t_1, __args: *mut AccountingAllocator) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_Zone_ptr) };
        *this.__tail() = __union_0_1_AccountingAllocator_ptr::new_AccountingAllocator_ptr(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Zone_ptr_ref(p1: in_place_index_t_0, __args: *mut Zone) -> Self {
        Self { __head: __alt_0_Zone_ptr::new_Zone_ptr_ref(in_place, __args) }
    }

    #[inline]
    pub unsafe fn new_Zone_ptr(p1: in_place_index_t_0, __args: *mut Zone) -> Self {
        Self { __head: __alt_0_Zone_ptr::new_Zone_ptr(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Wildcard_d78d {
    pub __tail: __union_0_1_Assumption_Assumption_ptr,
}

impl __union_0_0_Wildcard_d78d {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __variant_detail___alt_0_Wildcard_9161b {
        &raw const *self as *mut __variant_detail___alt_0_Wildcard_9161b
    }
}

impl __union_0_0_Wildcard_d78d {
    #[inline]
    pub unsafe fn new_Wildcard(p1: in_place_index_t_0, __args: OptionMatch_Assumption_Wildcard) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_1_Assumption_Assumption_ptr) };
        *this.__head() = __variant_detail___alt_0_Wildcard_9161b::new_Wildcard(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_0a3a9 {
    pub __tail: __variant_detail___union_0_1_Kind_Kind_ptr_28243,
}

impl __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_0a3a9 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __variant_detail___alt_0_Wildcard_10f52 {
        &raw const *self as *mut __variant_detail___alt_0_Wildcard_10f52
    }
}

impl __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_0a3a9 {
    #[inline]
    pub unsafe fn new_1_Kind_ref(p1: in_place_index_t_1, __args: ChangeOp_Kind) -> Self {
        Self { __tail: __variant_detail___union_0_1_Kind_Kind_ptr_28243::new_Kind_ref(in_place_index_0, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Wildcard_04cc {
    pub __tail: __union_0_1_17ff,
}

impl __union_0_0_Wildcard_04cc {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __variant_detail___alt_0_Wildcard_02869 {
        &raw const *self as *mut __variant_detail___alt_0_Wildcard_02869
    }
}

impl __union_0_0_Wildcard_04cc {
    #[inline]
    pub unsafe fn new_1_RegisterRepresentation_ref(p1: in_place_index_t_1, __args: RegisterRepresentation) -> Self {
        Self { __tail: __union_0_1_17ff::new_RegisterRepresentation_ref(in_place_index_0, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_9e9a3 {
    pub __tail: __variant_detail___union_0_1_Kind_Kind_ptr_33cf8,
}

impl __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_9e9a3 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __variant_detail___alt_0_Wildcard_20b9e {
        &raw const *self as *mut __variant_detail___alt_0_Wildcard_20b9e
    }
}

impl __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_9e9a3 {
    #[inline]
    pub unsafe fn new_1_Kind_ref(p1: in_place_index_t_1, __args: WordBinopOp_Kind) -> Self {
        Self { __tail: __variant_detail___union_0_1_Kind_Kind_ptr_33cf8::new_Kind_ref(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_2_Kind_ptr_ref(p1: in_place_index_t_2, __args: *mut WordBinopOp_Kind) -> Self {
        Self { __tail: __variant_detail___union_0_1_Kind_Kind_ptr_33cf8::new_1_Kind_ptr_ref(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_Wildcard(p1: in_place_index_t_0, __args: detail_OptionMatch_Kind_Wildcard_b3c1e) -> Self {
        let mut this = Self { __tail: rt::room!(__variant_detail___union_0_1_Kind_Kind_ptr_33cf8) };
        *this.__head() = __variant_detail___alt_0_Wildcard_20b9e::new_Wildcard(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Wildcard_5c96 {
    pub __tail: __union_0_1_b154,
}

impl __union_0_0_Wildcard_5c96 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __variant_detail___alt_0_Wildcard_58f83 {
        &raw const *self as *mut __variant_detail___alt_0_Wildcard_58f83
    }
}

impl __union_0_0_Wildcard_5c96 {
    #[inline]
    pub unsafe fn new_1_WordRepresentation_ref(p1: in_place_index_t_1, __args: WordRepresentation) -> Self {
        Self { __tail: __union_0_1_b154::new_WordRepresentation_ref(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_2_WordRepresentation_ptr_ref(p1: in_place_index_t_2, __args: *mut WordRepresentation) -> Self {
        Self { __tail: __union_0_1_b154::new_1_WordRepresentation_ptr_ref(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_Wildcard(p1: in_place_index_t_0, __args: OptionMatch_WordRepresentation_Wildcard) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_1_b154) };
        *this.__head() = __variant_detail___alt_0_Wildcard_58f83::new_Wildcard(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Wildcard_9561 {
    pub __tail: __union_0_1_OpIndex_OpIndex_ptr_f32,
}

impl __union_0_0_Wildcard_9561 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __variant_detail___alt_0_Wildcard_d8dbc {
        &raw const *self as *mut __variant_detail___alt_0_Wildcard_d8dbc
    }
}

impl __union_0_0_Wildcard_9561 {
    #[inline]
    pub unsafe fn new_2_V_Float32_ptr_ref(p1: in_place_index_t_2, __args: *mut V_Float32) -> Self {
        Self { __tail: __union_0_1_OpIndex_OpIndex_ptr_f32::new_1_V_Float32_ptr_ref(in_place_index_1, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Wildcard_OpIndex_OpIndex_ptr {
    pub __tail: __union_0_1_OpIndex_OpIndex_ptr,
}

impl __union_0_0_Wildcard_OpIndex_OpIndex_ptr {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __variant_detail___alt_0_Wildcard_7e290 {
        &raw const *self as *mut __variant_detail___alt_0_Wildcard_7e290
    }
}

impl __union_0_0_Wildcard_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_2_V_Word_ptr_ref(p1: in_place_index_t_2, __args: *mut V_Word) -> Self {
        Self { __tail: __union_0_1_OpIndex_OpIndex_ptr::new_1_V_Word_ptr_ref(in_place_index_1, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Wildcard_ca23 {
    pub __tail: __union_0_1_OpIndex_OpIndex_ptr_u32,
}

impl __union_0_0_Wildcard_ca23 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __variant_detail___alt_0_Wildcard_64044 {
        &raw const *self as *mut __variant_detail___alt_0_Wildcard_64044
    }
}

impl __union_0_0_Wildcard_ca23 {
    #[inline]
    pub unsafe fn new_2_V_Word32_ptr_ref(p1: in_place_index_t_2, __args: *mut V_Word32) -> Self {
        Self { __tail: __union_0_1_OpIndex_OpIndex_ptr_u32::new_1_V_Word32_ptr_ref(in_place_index_1, __args) }
    }

    #[inline]
    pub unsafe fn new_3_u32_ref(p1: in_place_index_t_3, __args: u32) -> Self {
        Self { __tail: __union_0_1_OpIndex_OpIndex_ptr_u32::new_2_u32_ref(in_place_index_2, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_Wildcard_37b1 {
    pub __tail: __union_0_1_OpIndex_OpIndex_ptr_usize,
}

impl __union_0_0_Wildcard_37b1 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __variant_detail___alt_0_Wildcard_5cfc1 {
        &raw const *self as *mut __variant_detail___alt_0_Wildcard_5cfc1
    }
}

impl __union_0_0_Wildcard_37b1 {
    #[inline]
    pub unsafe fn new_2_V_Word64_ptr_ref(p1: in_place_index_t_2, __args: *mut V_Word64) -> Self {
        Self { __tail: __union_0_1_OpIndex_OpIndex_ptr_usize::new_1_V_Word64_ptr_ref(in_place_index_1, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_0_WasmValue_MessageTemplate {
    pub __head: __alt_0_WasmValue,
}

impl __union_0_0_WasmValue_MessageTemplate {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_1_MessageTemplate {
        &raw const *self as *mut __union_0_1_MessageTemplate
    }
}

impl __union_0_0_WasmValue_MessageTemplate {
    #[inline]
    pub unsafe fn new_1_MessageTemplate(p1: in_place_index_t_1, __args: MessageTemplate) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_WasmValue) };
        *this.__tail() = __union_0_1_MessageTemplate::new_MessageTemplate(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { __head: __alt_0_WasmValue::new(in_place) } }

    #[inline]
    pub unsafe fn new_WasmValue(p1: in_place_index_t_0, __args: *mut WasmValue) -> Self {
        Self { __head: __alt_0_WasmValue::new_WasmValue(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_pair_Register_ValueKind {
    pub __head: __alt_1_pair_Register_ValueKind,
}

impl __union_0_1_pair_Register_ValueKind {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_pair_Register_ValueKind {
    #[inline]
    pub unsafe fn new_pair_Register_ValueKind(p1: in_place_index_t_0, __args: pair_Register_ValueKind) -> Self {
        Self { __head: __alt_1_pair_Register_ValueKind::new_pair_Register_ValueKind(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_Err__TemporalError {
    pub __head: __alt_1_Err__TemporalError,
}

impl __union_0_1_Err__TemporalError {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_Err__TemporalError {
    #[inline]
    pub unsafe fn new_Err__TemporalError(p1: in_place_index_t_0, __args: *mut Err__TemporalError) -> Self {
        Self { __head: __alt_1_Err__TemporalError::new_Err__TemporalError(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_Local_Value {
    pub __head: __alt_1_Local_Value,
}

impl __union_0_1_Local_Value {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_Local_Value {
    #[inline]
    pub unsafe fn new_Local_Value(p1: in_place_index_t_0, __args: Local_Value) -> Self {
        Self { __head: __alt_1_Local_Value::new_Local_Value(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_AccountingAllocator_ptr {
    pub __head: __alt_1_AccountingAllocator_ptr,
}

impl __union_0_1_AccountingAllocator_ptr {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_AccountingAllocator_ptr {
    #[inline]
    pub unsafe fn new_AccountingAllocator_ptr(p1: in_place_index_t_0, __args: *mut AccountingAllocator) -> Self {
        Self { __head: __alt_1_AccountingAllocator_ptr::new_AccountingAllocator_ptr(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_038a {
    pub __dummy: i8,
}

impl __union_0_1_038a {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_CompareOperationHint {
        &raw const *self as *mut __alt_1_CompareOperationHint
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2_BinaryOperationHint {
        &raw const *self as *mut __union_0_2_BinaryOperationHint
    }
}

impl __union_0_1_038a {
    #[inline]
    pub unsafe fn new_1_BinaryOperationHint_ref(p1: in_place_index_t_1, __args: BinaryOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__tail() = __union_0_2_BinaryOperationHint::new_BinaryOperationHint_ref(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_CompareOperationHint_ref(p1: in_place_index_t_0, __args: CompareOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = __alt_1_CompareOperationHint::new_CompareOperationHint_ref(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_b4ed {
    pub __head: __alt_1_TimedHistogramUpdate,
}

impl __union_0_1_b4ed {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2_StatsCounterUpdate {
        &raw const *self as *mut __union_0_2_StatsCounterUpdate
    }
}

impl __union_0_1_b4ed {
    #[inline]
    pub unsafe fn new_1_StatsCounterUpdate(
        p1: in_place_index_t_1,
        __args: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        let mut this = Self { __head: rt::room!(__alt_1_TimedHistogramUpdate) };
        *this.__tail() = __union_0_2_StatsCounterUpdate::new_StatsCounterUpdate(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_TimedHistogramUpdate(
        p1: in_place_index_t_0,
        __args: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { __head: __alt_1_TimedHistogramUpdate::new_TimedHistogramUpdate(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_MessageTemplate {
    pub __head: __alt_1_MessageTemplate,
}

impl __union_0_1_MessageTemplate {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_MessageTemplate {
    #[inline]
    pub unsafe fn new_MessageTemplate(p1: in_place_index_t_0, __args: MessageTemplate) -> Self {
        Self { __head: __alt_1_MessageTemplate::new_MessageTemplate(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_LargePageIterator {
    pub __head: __alt_1_LargePageIterator,
}

impl __union_0_1_LargePageIterator {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_2 { &raw const *self as *mut __union_0_2 }
}

impl __union_0_1_LargePageIterator {
    #[inline]
    pub unsafe fn new_LargePageIterator(p1: in_place_index_t_0, __args: LargePageIterator) -> Self {
        Self { __head: __alt_1_LargePageIterator::new_LargePageIterator(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_Assumption_Assumption_ptr {
    pub __tail: __union_0_2_Assumption_ptr,
}

impl __union_0_1_Assumption_Assumption_ptr {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_Assumption { &raw const *self as *mut __alt_1_Assumption }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_0_1_Kind_Kind_ptr_28243 {
    pub __tail: __variant_detail___union_0_2_Kind_ptr_3baa3,
}

impl __variant_detail___union_0_1_Kind_Kind_ptr_28243 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __variant_detail___alt_1_Kind_75262 {
        &raw const *self as *mut __variant_detail___alt_1_Kind_75262
    }
}

impl __variant_detail___union_0_1_Kind_Kind_ptr_28243 {
    #[inline]
    pub unsafe fn new_Kind_ref(p1: in_place_index_t_0, __args: ChangeOp_Kind) -> Self {
        let mut this = Self { __tail: rt::room!(__variant_detail___union_0_2_Kind_ptr_3baa3) };
        *this.__head() = __variant_detail___alt_1_Kind_75262::new_Kind_ref(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_OpIndex_OpIndex_ptr_f32 {
    pub __tail: __union_0_2_OpIndex_ptr_f32,
}

impl __union_0_1_OpIndex_OpIndex_ptr_f32 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_OpIndex { &raw const *self as *mut __alt_1_OpIndex }
}

impl __union_0_1_OpIndex_OpIndex_ptr_f32 {
    #[inline]
    pub unsafe fn new_1_V_Float32_ptr_ref(p1: in_place_index_t_1, __args: *mut V_Float32) -> Self {
        Self { __tail: __union_0_2_OpIndex_ptr_f32::new_V_Float32_ptr_ref(in_place_index_0, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_OpIndex_OpIndex_ptr_u32 {
    pub __tail: __union_0_2_OpIndex_ptr_u32,
}

impl __union_0_1_OpIndex_OpIndex_ptr_u32 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_OpIndex { &raw const *self as *mut __alt_1_OpIndex }
}

impl __union_0_1_OpIndex_OpIndex_ptr_u32 {
    #[inline]
    pub unsafe fn new_1_V_Word32_ptr_ref(p1: in_place_index_t_1, __args: *mut V_Word32) -> Self {
        Self { __tail: __union_0_2_OpIndex_ptr_u32::new_V_Word32_ptr_ref(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_2_u32_ref(p1: in_place_index_t_2, __args: u32) -> Self {
        Self { __tail: __union_0_2_OpIndex_ptr_u32::new_1_u32_ref(in_place_index_1, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_OpIndex_OpIndex_ptr_usize {
    pub __tail: __union_0_2_OpIndex_ptr_usize,
}

impl __union_0_1_OpIndex_OpIndex_ptr_usize {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_OpIndex { &raw const *self as *mut __alt_1_OpIndex }
}

impl __union_0_1_OpIndex_OpIndex_ptr_usize {
    #[inline]
    pub unsafe fn new_1_V_Word64_ptr_ref(p1: in_place_index_t_1, __args: *mut V_Word64) -> Self {
        Self { __tail: __union_0_2_OpIndex_ptr_usize::new_V_Word64_ptr_ref(in_place_index_0, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_OpIndex_OpIndex_ptr {
    pub __tail: __union_0_2_OpIndex_ptr,
}

impl __union_0_1_OpIndex_OpIndex_ptr {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_OpIndex { &raw const *self as *mut __alt_1_OpIndex }
}

impl __union_0_1_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_1_V_Word_ptr_ref(p1: in_place_index_t_1, __args: *mut V_Word) -> Self {
        Self { __tail: __union_0_2_OpIndex_ptr::new_V_Word_ptr_ref(in_place_index_0, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_17ff {
    pub __tail: __union_0_2_RegisterRepresentation_ptr,
}

impl __union_0_1_17ff {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_RegisterRepresentation {
        &raw const *self as *mut __alt_1_RegisterRepresentation
    }
}

impl __union_0_1_17ff {
    #[inline]
    pub unsafe fn new_RegisterRepresentation_ref(p1: in_place_index_t_0, __args: RegisterRepresentation) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_2_RegisterRepresentation_ptr) };
        *this.__head() = __alt_1_RegisterRepresentation::new_RegisterRepresentation_ref(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_0_1_Kind_Kind_ptr_33cf8 {
    pub __tail: __variant_detail___union_0_2_Kind_ptr_63df5,
}

impl __variant_detail___union_0_1_Kind_Kind_ptr_33cf8 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __variant_detail___alt_1_Kind_ce9c4 {
        &raw const *self as *mut __variant_detail___alt_1_Kind_ce9c4
    }
}

impl __variant_detail___union_0_1_Kind_Kind_ptr_33cf8 {
    #[inline]
    pub unsafe fn new_1_Kind_ptr_ref(p1: in_place_index_t_1, __args: *mut WordBinopOp_Kind) -> Self {
        Self { __tail: __variant_detail___union_0_2_Kind_ptr_63df5::new_Kind_ptr_ref(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_Kind_ref(p1: in_place_index_t_0, __args: WordBinopOp_Kind) -> Self {
        let mut this = Self { __tail: rt::room!(__variant_detail___union_0_2_Kind_ptr_63df5) };
        *this.__head() = __variant_detail___alt_1_Kind_ce9c4::new_Kind_ref(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_1_b154 {
    pub __tail: __union_0_2_WordRepresentation_ptr,
}

impl __union_0_1_b154 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_WordRepresentation {
        &raw const *self as *mut __alt_1_WordRepresentation
    }
}

impl __union_0_1_b154 {
    #[inline]
    pub unsafe fn new_1_WordRepresentation_ptr_ref(p1: in_place_index_t_1, __args: *mut WordRepresentation) -> Self {
        Self { __tail: __union_0_2_WordRepresentation_ptr::new_WordRepresentation_ptr_ref(in_place_index_0, __args) }
    }

    #[inline]
    pub unsafe fn new_WordRepresentation_ref(p1: in_place_index_t_0, __args: WordRepresentation) -> Self {
        let mut this = Self { __tail: rt::room!(__union_0_2_WordRepresentation_ptr) };
        *this.__head() = __alt_1_WordRepresentation::new_WordRepresentation_ref(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2_BinaryOperationHint {
    pub __dummy: i8,
}

impl __union_0_2_BinaryOperationHint {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_2_BinaryOperationHint {
        &raw const *self as *mut __alt_2_BinaryOperationHint
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_3 { &raw const *self as *mut __union_0_3 }
}

impl __union_0_2_BinaryOperationHint {
    #[inline]
    pub unsafe fn new_BinaryOperationHint_ref(p1: in_place_index_t_0, __args: BinaryOperationHint) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = __alt_2_BinaryOperationHint::new_BinaryOperationHint_ref(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2_StatsCounterUpdate {
    pub __head: __alt_2_StatsCounterUpdate,
}

impl __union_0_2_StatsCounterUpdate {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_3 { &raw const *self as *mut __union_0_3 }
}

impl __union_0_2_StatsCounterUpdate {
    #[inline]
    pub unsafe fn new_StatsCounterUpdate(
        p1: in_place_index_t_0,
        __args: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { __head: __alt_2_StatsCounterUpdate::new_StatsCounterUpdate(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2_Assumption_ptr {
    pub __head: __alt_2_Assumption_ptr,
}

impl __union_0_2_Assumption_ptr {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_3 { &raw const *self as *mut __union_0_3 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_0_2_Kind_ptr_3baa3 {
    pub __head: __variant_detail___alt_2_Kind_ptr_464db,
}

impl __variant_detail___union_0_2_Kind_ptr_3baa3 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_3 { &raw const *self as *mut __union_0_3 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2_OpIndex_ptr_f32 {
    pub __head: __alt_2_OpIndex_ptr,
}

impl __union_0_2_OpIndex_ptr_f32 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_3_f32 { &raw const *self as *mut __union_0_3_f32 }
}

impl __union_0_2_OpIndex_ptr_f32 {
    #[inline]
    pub unsafe fn new_V_Float32_ptr_ref(p1: in_place_index_t_0, __args: *mut V_Float32) -> Self {
        Self { __head: __alt_2_OpIndex_ptr::new_V_Float32_ptr_ref(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2_OpIndex_ptr_u32 {
    pub __head: __alt_2_OpIndex_ptr,
}

impl __union_0_2_OpIndex_ptr_u32 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_3_u32 { &raw const *self as *mut __union_0_3_u32 }
}

impl __union_0_2_OpIndex_ptr_u32 {
    #[inline]
    pub unsafe fn new_1_u32_ref(p1: in_place_index_t_1, __args: u32) -> Self {
        let mut this = Self { __head: rt::room!(__alt_2_OpIndex_ptr) };
        *this.__tail() = __union_0_3_u32::new_u32_ref(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_V_Word32_ptr_ref(p1: in_place_index_t_0, __args: *mut V_Word32) -> Self {
        Self { __head: __alt_2_OpIndex_ptr::new_V_Word32_ptr_ref(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2_OpIndex_ptr_usize {
    pub __head: __alt_2_OpIndex_ptr,
}

impl __union_0_2_OpIndex_ptr_usize {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_3_usize { &raw const *self as *mut __union_0_3_usize }
}

impl __union_0_2_OpIndex_ptr_usize {
    #[inline]
    pub unsafe fn new_V_Word64_ptr_ref(p1: in_place_index_t_0, __args: *mut V_Word64) -> Self {
        Self { __head: __alt_2_OpIndex_ptr::new_V_Word64_ptr_ref(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2_OpIndex_ptr {
    pub __head: __alt_2_OpIndex_ptr,
}

impl __union_0_2_OpIndex_ptr {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_3 { &raw const *self as *mut __union_0_3 }
}

impl __union_0_2_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_V_Word_ptr_ref(p1: in_place_index_t_0, __args: *mut V_Word) -> Self {
        Self { __head: __alt_2_OpIndex_ptr::new_V_Word_ptr_ref(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2_RegisterRepresentation_ptr {
    pub __head: __alt_2_RegisterRepresentation_ptr,
}

impl __union_0_2_RegisterRepresentation_ptr {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_3 { &raw const *self as *mut __union_0_3 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___union_0_2_Kind_ptr_63df5 {
    pub __head: __variant_detail___alt_2_Kind_ptr_ceb51,
}

impl __variant_detail___union_0_2_Kind_ptr_63df5 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_3 { &raw const *self as *mut __union_0_3 }
}

impl __variant_detail___union_0_2_Kind_ptr_63df5 {
    #[inline]
    pub unsafe fn new_Kind_ptr_ref(p1: in_place_index_t_0, __args: *mut WordBinopOp_Kind) -> Self {
        Self { __head: __variant_detail___alt_2_Kind_ptr_ceb51::new_Kind_ptr_ref(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_2_WordRepresentation_ptr {
    pub __head: __alt_2_WordRepresentation_ptr,
}

impl __union_0_2_WordRepresentation_ptr {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_3 { &raw const *self as *mut __union_0_3 }
}

impl __union_0_2_WordRepresentation_ptr {
    #[inline]
    pub unsafe fn new_WordRepresentation_ptr_ref(p1: in_place_index_t_0, __args: *mut WordRepresentation) -> Self {
        Self { __head: __alt_2_WordRepresentation_ptr::new_WordRepresentation_ptr_ref(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_3_f32 {
    pub __head: __alt_3_f32,
}

impl __union_0_3_f32 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_4 { &raw const *self as *mut __union_0_4 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_3_u32 {
    pub __head: __alt_3_u32,
}

impl __union_0_3_u32 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_4 { &raw const *self as *mut __union_0_4 }
}

impl __union_0_3_u32 {
    #[inline]
    pub unsafe fn new_u32_ref(p1: in_place_index_t_0, __args: u32) -> Self {
        Self { __head: __alt_3_u32::new_u32_ref(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_0_3_usize {
    pub __head: __alt_3_usize,
}

impl __union_0_3_usize {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_0_4 { &raw const *self as *mut __union_0_4 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_Ok__string_ed4d {
    pub bytes: [u64; 4],
}

impl __union_1_0_Ok__string_ed4d {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__string { &raw const *self as *mut __alt_0_Ok__string }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_Ok__string_ed4d {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn ctor_Ok__string(this: *mut Self, p1: in_place_index_t_0, __args: *mut Ok__string) {
        __alt_0_Ok__string::ctor_Ok__string((*this).__head(), in_place, __args);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_6e19 {
    pub bytes: [u64; 4],
}

impl __union_1_0_6e19 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__unique_ptr_Duration {
        &raw const *self as *mut __alt_0_Ok__unique_ptr_Duration
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_6e19 {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Duration(p1: in_place_index_t_0, __args: *mut Ok__unique_ptr_Duration) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__unique_ptr_Duration::new_Ok__unique_ptr_Duration(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_9039 {
    pub bytes: [u64; 4],
}

impl __union_1_0_9039 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__unique_ptr_Instant {
        &raw const *self as *mut __alt_0_Ok__unique_ptr_Instant
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_9039 {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Instant(p1: in_place_index_t_0, __args: *mut Ok__unique_ptr_Instant) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__unique_ptr_Instant::new_Ok__unique_ptr_Instant(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_8c1f {
    pub bytes: [u64; 4],
}

impl __union_1_0_8c1f {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__unique_ptr_ParsedDate {
        &raw const *self as *mut __alt_0_Ok__unique_ptr_ParsedDate
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_8c1f {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ParsedDate(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_ParsedDate,
    ) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__unique_ptr_ParsedDate::new_Ok__unique_ptr_ParsedDate(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_abd6 {
    pub bytes: [u64; 4],
}

impl __union_1_0_abd6 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__unique_ptr_ParsedDateTime {
        &raw const *self as *mut __alt_0_Ok__unique_ptr_ParsedDateTime
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_abd6 {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ParsedDateTime(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_ParsedDateTime,
    ) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__unique_ptr_ParsedDateTime::new_Ok__unique_ptr_ParsedDateTime(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_fa01 {
    pub bytes: [u64; 4],
}

impl __union_1_0_fa01 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_cfa0 { &raw const *self as *mut __alt_0_cfa0 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_fa01 {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_58c6(p1: in_place_index_t_0, __args: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_cfa0::new_29d7(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_0bd9 {
    pub bytes: [u64; 4],
}

impl __union_1_0_0bd9 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__unique_ptr_PlainDate {
        &raw const *self as *mut __alt_0_Ok__unique_ptr_PlainDate
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_0bd9 {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainDate(p1: in_place_index_t_0, __args: *mut Ok__unique_ptr_PlainDate) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__unique_ptr_PlainDate::new_Ok__unique_ptr_PlainDate(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_c846 {
    pub bytes: [u64; 4],
}

impl __union_1_0_c846 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__unique_ptr_PlainDateTime {
        &raw const *self as *mut __alt_0_Ok__unique_ptr_PlainDateTime
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_c846 {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainDateTime(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_PlainDateTime,
    ) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__unique_ptr_PlainDateTime::new_Ok__unique_ptr_PlainDateTime(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_71a5 {
    pub bytes: [u64; 4],
}

impl __union_1_0_71a5 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__unique_ptr_PlainMonthDay {
        &raw const *self as *mut __alt_0_Ok__unique_ptr_PlainMonthDay
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_71a5 {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainMonthDay(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_PlainMonthDay,
    ) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__unique_ptr_PlainMonthDay::new_Ok__unique_ptr_PlainMonthDay(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_f38e {
    pub bytes: [u64; 4],
}

impl __union_1_0_f38e {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__unique_ptr_PlainTime {
        &raw const *self as *mut __alt_0_Ok__unique_ptr_PlainTime
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_f38e {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainTime(p1: in_place_index_t_0, __args: *mut Ok__unique_ptr_PlainTime) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__unique_ptr_PlainTime::new_Ok__unique_ptr_PlainTime(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_4829 {
    pub bytes: [u64; 4],
}

impl __union_1_0_4829 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__unique_ptr_PlainYearMonth {
        &raw const *self as *mut __alt_0_Ok__unique_ptr_PlainYearMonth
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_4829 {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__unique_ptr_PlainYearMonth(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_PlainYearMonth,
    ) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__unique_ptr_PlainYearMonth::new_Ok__unique_ptr_PlainYearMonth(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_0054 {
    pub __head: __alt_0_Ok__unique_ptr_Provider,
}

impl __union_1_0_0054 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__monostate {
        &raw const *self as *mut __union_1_1_Err__monostate
    }
}

impl __union_1_0_0054 {
    #[inline]
    pub unsafe fn new_1_Err__monostate(p1: in_place_index_t_1, __args: Err__monostate) -> Self {
        let mut this = Self { __head: rt::room!(__alt_0_Ok__unique_ptr_Provider) };
        *this.__tail() = __union_1_1_Err__monostate::new_Err__monostate(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__unique_ptr_Provider(p1: in_place_index_t_0, __args: *mut Ok__unique_ptr_Provider) -> Self {
        Self { __head: __alt_0_Ok__unique_ptr_Provider::new_Ok__unique_ptr_Provider(in_place, __args) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_f45c {
    pub bytes: [u64; 4],
}

impl __union_1_0_f45c {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__unique_ptr_ZonedDateTime {
        &raw const *self as *mut __alt_0_Ok__unique_ptr_ZonedDateTime
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_f45c {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__unique_ptr_ZonedDateTime(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_ZonedDateTime,
    ) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__unique_ptr_ZonedDateTime::new_Ok__unique_ptr_ZonedDateTime(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_0_ca76 {
    pub bytes: [u64; 4],
}

impl __union_1_0_ca76 {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_0_Ok__OwnedRelativeTo {
        &raw const *self as *mut __alt_0_Ok__OwnedRelativeTo
    }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_1_Err__TemporalError {
        &raw const *self as *mut __union_1_1_Err__TemporalError
    }
}

impl __union_1_0_ca76 {
    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__tail() = __union_1_1_Err__TemporalError::new_Err__TemporalError(in_place_index_0, __args);
        this
    }

    #[inline]
    pub unsafe fn new_Ok__OwnedRelativeTo(p1: in_place_index_t_0, __args: *mut Ok__OwnedRelativeTo) -> Self {
        let mut this = Self { bytes: [0; 4] };
        *this.__head() = __alt_0_Ok__OwnedRelativeTo::new_Ok__OwnedRelativeTo(in_place, __args);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_Err__monostate {
    pub __dummy: i8,
}

impl __union_1_1_Err__monostate {
    #[inline(always)]
    pub unsafe fn __head(&self) -> *mut __alt_1_Err__monostate { &raw const *self as *mut __alt_1_Err__monostate }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_2 { &raw const *self as *mut __union_1_2 }
}

impl __union_1_1_Err__monostate {
    #[inline]
    pub unsafe fn new_Err__monostate(p1: in_place_index_t_0, __args: Err__monostate) -> Self {
        let mut this = Self { __dummy: 0 };
        *this.__head() = __alt_1_Err__monostate::new_Err__monostate(in_place, __args);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __union_1_1_Err__TemporalError {
    pub __head: __alt_1_Err__TemporalError,
}

impl __union_1_1_Err__TemporalError {
    #[inline(always)]
    pub unsafe fn __dummy(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __tail(&self) -> *mut __union_1_2 { &raw const *self as *mut __union_1_2 }
}

impl __union_1_1_Err__TemporalError {
    #[inline]
    pub unsafe fn new_Err__TemporalError(p1: in_place_index_t_0, __args: *mut Err__TemporalError) -> Self {
        Self { __head: __alt_1_Err__TemporalError::new_Err__TemporalError(in_place, __args) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_Ok__string_Err__TemporalError {
    pub __data: __union_1_0_Ok__string_ed4d,
    pub __index: u8,
}

impl __base_1_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_Ok__string_ed4d::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_35f7 {
    pub __data: __union_1_0_6e19,
    pub __index: u8,
}

impl __base_1_35f7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_6e19::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_a0c7 {
    pub __data: __union_1_0_9039,
    pub __index: u8,
}

impl __base_1_a0c7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_9039::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_6b92 {
    pub __data: __union_1_0_8c1f,
    pub __index: u8,
}

impl __base_1_6b92 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_8c1f::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_ffd6 {
    pub __data: __union_1_0_abd6,
    pub __index: u8,
}

impl __base_1_ffd6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_abd6::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_3fdb {
    pub __data: __union_1_0_fa01,
    pub __index: u8,
}

impl __base_1_3fdb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_fa01::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_09c9 {
    pub __data: __union_1_0_0bd9,
    pub __index: u8,
}

impl __base_1_09c9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_0bd9::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_c10e {
    pub __data: __union_1_0_c846,
    pub __index: u8,
}

impl __base_1_c10e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_c846::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_d2eb {
    pub __data: __union_1_0_71a5,
    pub __index: u8,
}

impl __base_1_d2eb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_71a5::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_bf79 {
    pub __data: __union_1_0_f38e,
    pub __index: u8,
}

impl __base_1_bf79 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_f38e::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_bb6b {
    pub __data: __union_1_0_4829,
    pub __index: u8,
}

impl __base_1_bb6b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_4829::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_022d {
    pub __data: __union_1_0_0054,
    pub __index: u8,
}

impl __base_1_022d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_0054::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_556e {
    pub __data: __union_1_0_f45c,
    pub __index: u8,
}

impl __base_1_556e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_f45c::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_1_5b56 {
    pub __data: __union_1_0_ca76,
    pub __index: u8,
}

impl __base_1_5b56 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __union_1_0_ca76::dtor(&raw mut (*this).__data); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_i32_pair_Register_ValueKind {
    pub __data: __union_0_0_i32_pair_Register_ValueKind,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_monostate_f173 {
    pub __data: __union_0_0_monostate_f731,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Ok__bool_Err__TemporalError {
    pub __data: __union_0_0_Ok__bool_Err__TemporalError,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Ok__f64_Err__TemporalError {
    pub __data: __union_0_0_Ok__f64_Err__TemporalError,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Ok__isize_Err__TemporalError {
    pub __data: __union_0_0_Ok__isize_Err__TemporalError,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Ok__i8_Err__TemporalError {
    pub __data: __union_0_0_Ok__i8_Err__TemporalError,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Ok__TimeZone_2da2 {
    pub __data: __union_0_0_Ok__TimeZone_d7b8,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_f6e5 {
    pub __data: __union_0_0_cb65,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_0e5e {
    pub __data: __union_0_0_078a,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_PageIterator_LargePageIterator {
    pub __data: __union_0_0_PageIterator_22c9,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Zone_ptr_6c10 {
    pub __data: __union_0_0_Zone_ptr_c1ff,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Wildcard_c059 {
    pub __data: __union_0_0_Wildcard_d78d,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___base_0_Wildcard_Kind_Kind_ptr_44a82 {
    pub __data: __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_0a3a9,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Wildcard_bde9 {
    pub __data: __union_0_0_Wildcard_04cc,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___base_0_Wildcard_Kind_Kind_ptr_29888 {
    pub __data: __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_9e9a3,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Wildcard_2a3e {
    pub __data: __union_0_0_Wildcard_5c96,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Wildcard_aae4 {
    pub __data: __union_0_0_Wildcard_9561,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Wildcard_OpIndex_OpIndex_ptr {
    pub __data: __union_0_0_Wildcard_OpIndex_OpIndex_ptr,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Wildcard_ec52 {
    pub __data: __union_0_0_Wildcard_ca23,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_Wildcard_3f23 {
    pub __data: __union_0_0_Wildcard_37b1,
    pub __index: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __base_0_WasmValue_MessageTemplate {
    pub __data: __union_0_0_WasmValue_MessageTemplate,
    pub __index: u8,
}

impl __base_1_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn ctor_0_Ok__string(this: *mut Self, p1: in_place_index_t_0, __args: *mut Ok__string) {
        __union_1_0_Ok__string_ed4d::ctor_Ok__string(&raw mut (*this).__data, in_place_index_0, __args);
        (*this).__index = 0;
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_Ok__string_ed4d::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_35f7 {
    #[inline]
    pub unsafe fn new_0_Ok__unique_ptr_Duration(p1: in_place_index_t_0, __args: *mut Ok__unique_ptr_Duration) -> Self {
        Self { __data: __union_1_0_6e19::new_Ok__unique_ptr_Duration(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_6e19::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_a0c7 {
    #[inline]
    pub unsafe fn new_0_Ok__unique_ptr_Instant(p1: in_place_index_t_0, __args: *mut Ok__unique_ptr_Instant) -> Self {
        Self { __data: __union_1_0_9039::new_Ok__unique_ptr_Instant(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_9039::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_6b92 {
    #[inline]
    pub unsafe fn new_0_Ok__unique_ptr_ParsedDate(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_ParsedDate,
    ) -> Self {
        Self { __data: __union_1_0_8c1f::new_Ok__unique_ptr_ParsedDate(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_8c1f::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_ffd6 {
    #[inline]
    pub unsafe fn new_0_Ok__unique_ptr_ParsedDateTime(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_ParsedDateTime,
    ) -> Self {
        Self { __data: __union_1_0_abd6::new_Ok__unique_ptr_ParsedDateTime(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_abd6::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_3fdb {
    #[inline]
    pub unsafe fn new_0_e15e(p1: in_place_index_t_0, __args: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        Self { __data: __union_1_0_fa01::new_58c6(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_fa01::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_09c9 {
    #[inline]
    pub unsafe fn new_0_Ok__unique_ptr_PlainDate(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_PlainDate,
    ) -> Self {
        Self { __data: __union_1_0_0bd9::new_Ok__unique_ptr_PlainDate(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_0bd9::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_c10e {
    #[inline]
    pub unsafe fn new_0_Ok__unique_ptr_PlainDateTime(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_PlainDateTime,
    ) -> Self {
        Self { __data: __union_1_0_c846::new_Ok__unique_ptr_PlainDateTime(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_c846::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_d2eb {
    #[inline]
    pub unsafe fn new_0_Ok__unique_ptr_PlainMonthDay(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_PlainMonthDay,
    ) -> Self {
        Self { __data: __union_1_0_71a5::new_Ok__unique_ptr_PlainMonthDay(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_71a5::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_bf79 {
    #[inline]
    pub unsafe fn new_0_Ok__unique_ptr_PlainTime(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_PlainTime,
    ) -> Self {
        Self { __data: __union_1_0_f38e::new_Ok__unique_ptr_PlainTime(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_f38e::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_bb6b {
    #[inline]
    pub unsafe fn new_0_Ok__unique_ptr_PlainYearMonth(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_PlainYearMonth,
    ) -> Self {
        Self { __data: __union_1_0_4829::new_Ok__unique_ptr_PlainYearMonth(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_4829::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_022d {
    #[inline]
    pub unsafe fn new_0_Ok__unique_ptr_Provider(p1: in_place_index_t_0, __args: *mut Ok__unique_ptr_Provider) -> Self {
        Self { __data: __union_1_0_0054::new_Ok__unique_ptr_Provider(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__monostate(p1: in_place_index_t_1, __args: Err__monostate) -> Self {
        Self { __data: __union_1_0_0054::new_1_Err__monostate(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_556e {
    #[inline]
    pub unsafe fn new_0_Ok__unique_ptr_ZonedDateTime(
        p1: in_place_index_t_0,
        __args: *mut Ok__unique_ptr_ZonedDateTime,
    ) -> Self {
        Self { __data: __union_1_0_f45c::new_Ok__unique_ptr_ZonedDateTime(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_f45c::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_1_5b56 {
    #[inline]
    pub unsafe fn new_0_Ok__OwnedRelativeTo(p1: in_place_index_t_0, __args: *mut Ok__OwnedRelativeTo) -> Self {
        Self { __data: __union_1_0_ca76::new_Ok__OwnedRelativeTo(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_1_0_ca76::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_0_i32_pair_Register_ValueKind {
    #[inline]
    pub unsafe fn new_0_i32(p1: in_place_index_t_0, __args: i32) -> Self {
        Self { __data: __union_0_0_i32_pair_Register_ValueKind::new_i32(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_pair_Register_ValueKind(p1: in_place_index_t_1, __args: pair_Register_ValueKind) -> Self {
        Self {
            __data: __union_0_0_i32_pair_Register_ValueKind::new_1_pair_Register_ValueKind(in_place_index_1, __args),
            __index: 1,
        }
    }
}

impl __base_0_monostate_f173 {
    #[inline]
    pub unsafe fn new_0_monostate(p1: in_place_index_t_0, __args: monostate) -> Self {
        Self { __data: __union_0_0_monostate_f731::new_monostate(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_CompareOperationHint_ref(p1: in_place_index_t_1, __args: CompareOperationHint) -> Self {
        Self {
            __data: __union_0_0_monostate_f731::new_1_CompareOperationHint_ref(in_place_index_1, __args),
            __index: 1,
        }
    }

    #[inline]
    pub unsafe fn new_2_BinaryOperationHint_ref(p1: in_place_index_t_2, __args: BinaryOperationHint) -> Self {
        Self { __data: __union_0_0_monostate_f731::new_2_BinaryOperationHint_ref(in_place_index_2, __args), __index: 2 }
    }
}

impl __base_0_Ok__bool_Err__TemporalError {
    #[inline]
    pub unsafe fn new_0_Ok__bool(p1: in_place_index_t_0, __args: Ok__bool) -> Self {
        Self { __data: __union_0_0_Ok__bool_Err__TemporalError::new_Ok__bool(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self {
            __data: __union_0_0_Ok__bool_Err__TemporalError::new_1_Err__TemporalError(in_place_index_1, __args),
            __index: 1,
        }
    }
}

impl __base_0_Ok__f64_Err__TemporalError {
    #[inline]
    pub unsafe fn new_0_Ok__f64(p1: in_place_index_t_0, __args: Ok__f64) -> Self {
        Self { __data: __union_0_0_Ok__f64_Err__TemporalError::new_Ok__f64(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self {
            __data: __union_0_0_Ok__f64_Err__TemporalError::new_1_Err__TemporalError(in_place_index_1, __args),
            __index: 1,
        }
    }
}

impl __base_0_Ok__isize_Err__TemporalError {
    #[inline]
    pub unsafe fn new_0_Ok__isize(p1: in_place_index_t_0, __args: Ok__isize) -> Self {
        Self { __data: __union_0_0_Ok__isize_Err__TemporalError::new_Ok__isize(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self {
            __data: __union_0_0_Ok__isize_Err__TemporalError::new_1_Err__TemporalError(in_place_index_1, __args),
            __index: 1,
        }
    }
}

impl __base_0_Ok__i8_Err__TemporalError {
    #[inline]
    pub unsafe fn new_0_Ok__i8(p1: in_place_index_t_0, __args: Ok__i8) -> Self {
        Self { __data: __union_0_0_Ok__i8_Err__TemporalError::new_Ok__i8(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self {
            __data: __union_0_0_Ok__i8_Err__TemporalError::new_1_Err__TemporalError(in_place_index_1, __args),
            __index: 1,
        }
    }
}

impl __base_0_Ok__TimeZone_2da2 {
    #[inline]
    pub unsafe fn new_0_Ok__TimeZone(p1: in_place_index_t_0, __args: *mut Ok__TimeZone) -> Self {
        Self { __data: __union_0_0_Ok__TimeZone_d7b8::new_Ok__TimeZone(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Err__TemporalError(p1: in_place_index_t_1, __args: *mut Err__TemporalError) -> Self {
        Self { __data: __union_0_0_Ok__TimeZone_d7b8::new_1_Err__TemporalError(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_0_f6e5 {
    #[inline]
    pub unsafe fn new_0_Local_WasmModuleObject(p1: in_place_index_t_0, __args: Local_WasmModuleObject) -> Self {
        Self { __data: __union_0_0_cb65::new_Local_WasmModuleObject(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_Local_Value(p1: in_place_index_t_1, __args: Local_Value) -> Self {
        Self { __data: __union_0_0_cb65::new_1_Local_Value(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_0_0e5e {
    #[inline]
    pub unsafe fn new_0_HistogramUpdate(
        p1: in_place_index_t_0,
        __args: *mut DelayedCounterUpdates_HistogramUpdate,
    ) -> Self {
        Self { __data: __union_0_0_078a::new_HistogramUpdate(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_TimedHistogramUpdate(
        p1: in_place_index_t_1,
        __args: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { __data: __union_0_0_078a::new_1_TimedHistogramUpdate(in_place_index_1, __args), __index: 1 }
    }

    #[inline]
    pub unsafe fn new_2_StatsCounterUpdate(
        p1: in_place_index_t_2,
        __args: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { __data: __union_0_0_078a::new_2_StatsCounterUpdate(in_place_index_2, __args), __index: 2 }
    }
}

impl __base_0_PageIterator_LargePageIterator {
    #[inline]
    pub unsafe fn new_0_PageIterator(p1: in_place_index_t_0, __args: PageIterator) -> Self {
        Self { __data: __union_0_0_PageIterator_22c9::new_PageIterator(in_place_index_0, __args), __index: 0 }
    }
}

impl __base_0_Zone_ptr_6c10 {
    #[inline]
    pub unsafe fn new_0_Zone_ptr_ref(p1: in_place_index_t_0, __args: *mut Zone) -> Self {
        Self { __data: __union_0_0_Zone_ptr_c1ff::new_Zone_ptr_ref(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_0_Zone_ptr(p1: in_place_index_t_0, __args: *mut Zone) -> Self {
        Self { __data: __union_0_0_Zone_ptr_c1ff::new_Zone_ptr(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_AccountingAllocator_ptr(p1: in_place_index_t_1, __args: *mut AccountingAllocator) -> Self {
        Self { __data: __union_0_0_Zone_ptr_c1ff::new_1_AccountingAllocator_ptr(in_place_index_1, __args), __index: 1 }
    }
}

impl __base_0_Wildcard_c059 {
    #[inline]
    pub unsafe fn new_0_Wildcard(p1: in_place_index_t_0, __args: OptionMatch_Assumption_Wildcard) -> Self {
        Self { __data: __union_0_0_Wildcard_d78d::new_Wildcard(in_place_index_0, __args), __index: 0 }
    }
}

impl __variant_detail___base_0_Wildcard_Kind_Kind_ptr_44a82 {
    #[inline]
    pub unsafe fn new_1_Kind_ref(p1: in_place_index_t_1, __args: ChangeOp_Kind) -> Self {
        Self {
            __data: __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_0a3a9::new_1_Kind_ref(in_place_index_1, __args),
            __index: 1,
        }
    }
}

impl __base_0_Wildcard_bde9 {
    #[inline]
    pub unsafe fn new_1_RegisterRepresentation_ref(p1: in_place_index_t_1, __args: RegisterRepresentation) -> Self {
        Self {
            __data: __union_0_0_Wildcard_04cc::new_1_RegisterRepresentation_ref(in_place_index_1, __args),
            __index: 1,
        }
    }
}

impl __variant_detail___base_0_Wildcard_Kind_Kind_ptr_29888 {
    #[inline]
    pub unsafe fn new_0_Wildcard(p1: in_place_index_t_0, __args: detail_OptionMatch_Kind_Wildcard_b3c1e) -> Self {
        Self {
            __data: __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_9e9a3::new_Wildcard(in_place_index_0, __args),
            __index: 0,
        }
    }

    #[inline]
    pub unsafe fn new_1_Kind_ref(p1: in_place_index_t_1, __args: WordBinopOp_Kind) -> Self {
        Self {
            __data: __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_9e9a3::new_1_Kind_ref(in_place_index_1, __args),
            __index: 1,
        }
    }

    #[inline]
    pub unsafe fn new_2_Kind_ptr_ref(p1: in_place_index_t_2, __args: *mut WordBinopOp_Kind) -> Self {
        Self {
            __data: __variant_detail___union_0_0_Wildcard_Kind_Kind_ptr_9e9a3::new_2_Kind_ptr_ref(
                in_place_index_2,
                __args,
            ),
            __index: 2,
        }
    }
}

impl __base_0_Wildcard_2a3e {
    #[inline]
    pub unsafe fn new_0_Wildcard(p1: in_place_index_t_0, __args: OptionMatch_WordRepresentation_Wildcard) -> Self {
        Self { __data: __union_0_0_Wildcard_5c96::new_Wildcard(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_WordRepresentation_ref(p1: in_place_index_t_1, __args: WordRepresentation) -> Self {
        Self { __data: __union_0_0_Wildcard_5c96::new_1_WordRepresentation_ref(in_place_index_1, __args), __index: 1 }
    }

    #[inline]
    pub unsafe fn new_2_WordRepresentation_ptr_ref(p1: in_place_index_t_2, __args: *mut WordRepresentation) -> Self {
        Self {
            __data: __union_0_0_Wildcard_5c96::new_2_WordRepresentation_ptr_ref(in_place_index_2, __args),
            __index: 2,
        }
    }
}

impl __base_0_Wildcard_aae4 {
    #[inline]
    pub unsafe fn new_2_V_Float32_ptr_ref(p1: in_place_index_t_2, __args: *mut V_Float32) -> Self {
        Self { __data: __union_0_0_Wildcard_9561::new_2_V_Float32_ptr_ref(in_place_index_2, __args), __index: 2 }
    }
}

impl __base_0_Wildcard_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_2_V_Word_ptr_ref(p1: in_place_index_t_2, __args: *mut V_Word) -> Self {
        Self {
            __data: __union_0_0_Wildcard_OpIndex_OpIndex_ptr::new_2_V_Word_ptr_ref(in_place_index_2, __args),
            __index: 2,
        }
    }
}

impl __base_0_Wildcard_ec52 {
    #[inline]
    pub unsafe fn new_2_V_Word32_ptr_ref(p1: in_place_index_t_2, __args: *mut V_Word32) -> Self {
        Self { __data: __union_0_0_Wildcard_ca23::new_2_V_Word32_ptr_ref(in_place_index_2, __args), __index: 2 }
    }

    #[inline]
    pub unsafe fn new_3_u32_ref(p1: in_place_index_t_3, __args: u32) -> Self {
        Self { __data: __union_0_0_Wildcard_ca23::new_3_u32_ref(in_place_index_3, __args), __index: 3 }
    }
}

impl __base_0_Wildcard_3f23 {
    #[inline]
    pub unsafe fn new_2_V_Word64_ptr_ref(p1: in_place_index_t_2, __args: *mut V_Word64) -> Self {
        Self { __data: __union_0_0_Wildcard_37b1::new_2_V_Word64_ptr_ref(in_place_index_2, __args), __index: 2 }
    }
}

impl __base_0_WasmValue_MessageTemplate {
    #[inline]
    pub unsafe fn new_0_WasmValue(p1: in_place_index_t_0, __args: *mut WasmValue) -> Self {
        Self { __data: __union_0_0_WasmValue_MessageTemplate::new_WasmValue(in_place_index_0, __args), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_0(p1: in_place_index_t_0) -> Self {
        Self { __data: __union_0_0_WasmValue_MessageTemplate::new(in_place_index_0), __index: 0 }
    }

    #[inline]
    pub unsafe fn new_1_MessageTemplate(p1: in_place_index_t_1, __args: MessageTemplate) -> Self {
        Self {
            __data: __union_0_0_WasmValue_MessageTemplate::new_1_MessageTemplate(in_place_index_1, __args),
            __index: 1,
        }
    }
}

impl __base_1_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_35f7 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_a0c7 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_6b92 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_ffd6 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_3fdb {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_09c9 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_c10e {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_d2eb {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_bf79 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_bb6b {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_022d {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_556e {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_5b56 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_0_i32_pair_Register_ValueKind {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_monostate_f173 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_Ok__bool_Err__TemporalError {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_0_Ok__f64_Err__TemporalError {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_0_Ok__isize_Err__TemporalError {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_0_Ok__i8_Err__TemporalError {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_0_Ok__TimeZone_2da2 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_0_0e5e {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_0_PageIterator_LargePageIterator {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_Wildcard_c059 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __variant_detail___base_0_Wildcard_Kind_Kind_ptr_44a82 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_Wildcard_bde9 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __variant_detail___base_0_Wildcard_Kind_Kind_ptr_29888 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_Wildcard_2a3e {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_Wildcard_aae4 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_Wildcard_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_Wildcard_ec52 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_Wildcard_3f23 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool { self.index() == variant_npos }
}

impl __base_0_WasmValue_MessageTemplate {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool { Self::index(this) == variant_npos }
}

impl __base_1_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_35f7 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_a0c7 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_6b92 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_ffd6 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_3fdb {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_09c9 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_c10e {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_d2eb {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_bf79 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_bb6b {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_022d {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_556e {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_5b56 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_0_i32_pair_Register_ValueKind {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_monostate_f173 {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_Ok__bool_Err__TemporalError {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_0_Ok__f64_Err__TemporalError {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_0_Ok__isize_Err__TemporalError {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_0_Ok__i8_Err__TemporalError {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_0_Ok__TimeZone_2da2 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_0_0e5e {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_0_PageIterator_LargePageIterator {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_Wildcard_c059 {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __variant_detail___base_0_Wildcard_Kind_Kind_ptr_44a82 {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_Wildcard_bde9 {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __variant_detail___base_0_Wildcard_Kind_Kind_ptr_29888 {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_Wildcard_2a3e {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_Wildcard_aae4 {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_Wildcard_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_Wildcard_ec52 {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_Wildcard_3f23 {
    #[inline]
    pub unsafe fn index(self) -> usize { if self.__index == 255 { variant_npos } else { self.__index as usize } }
}

impl __base_0_WasmValue_MessageTemplate {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        if (*this).__index == 255 { variant_npos } else { (*this).__index as usize }
    }
}

impl __base_1_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_35f7 {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_a0c7 {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_6b92 {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_ffd6 {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_3fdb {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_09c9 {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_c10e {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_d2eb {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_bf79 {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_bb6b {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_022d {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_556e {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_1_5b56 {
    #[inline]
    pub unsafe fn __as_base(this: *mut Self) -> *mut Self { this }
}

impl __base_0_monostate_f173 {
    #[inline]
    pub unsafe fn __as_base(this: *const Self) -> *const Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_7feb {
    pub base: __base_0_i32_pair_Register_ValueKind,
}

impl __dtor_7feb {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i32) -> Self {
        Self { base: __base_0_i32_pair_Register_ValueKind::new_0_i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: pair_Register_ValueKind) -> Self {
        Self { base: __base_0_i32_pair_Register_ValueKind::new_1_pair_Register_ValueKind(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_86c6 {
    pub base: __base_0_monostate_f173,
}

impl __dtor_86c6 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __base_0_monostate_f173::new_0_monostate(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: BinaryOperationHint) -> Self {
        Self { base: __base_0_monostate_f173::new_2_BinaryOperationHint_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: CompareOperationHint) -> Self {
        Self { base: __base_0_monostate_f173::new_1_CompareOperationHint_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_b9da {
    pub base: __base_0_Ok__bool_Err__TemporalError,
}

impl __dtor_b9da {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__bool) -> Self {
        Self { base: __base_0_Ok__bool_Err__TemporalError::new_0_Ok__bool(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_0_Ok__bool_Err__TemporalError::new_1_Err__TemporalError(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_464b {
    pub base: __base_0_Ok__f64_Err__TemporalError,
}

impl __dtor_464b {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__f64) -> Self {
        Self { base: __base_0_Ok__f64_Err__TemporalError::new_0_Ok__f64(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_0_Ok__f64_Err__TemporalError::new_1_Err__TemporalError(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_7316 {
    pub base: __base_0_Ok__isize_Err__TemporalError,
}

impl __dtor_7316 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__isize) -> Self {
        Self { base: __base_0_Ok__isize_Err__TemporalError::new_0_Ok__isize(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_0_Ok__isize_Err__TemporalError::new_1_Err__TemporalError(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_58f4 {
    pub base: __base_0_Ok__i8_Err__TemporalError,
}

impl __dtor_58f4 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__i8) -> Self {
        Self { base: __base_0_Ok__i8_Err__TemporalError::new_0_Ok__i8(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_0_Ok__i8_Err__TemporalError::new_1_Err__TemporalError(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_e2b1 {
    pub base: __base_0_Ok__TimeZone_2da2,
}

impl __dtor_e2b1 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut Ok__TimeZone) -> Self {
        Self { base: __base_0_Ok__TimeZone_2da2::new_0_Ok__TimeZone(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_0_Ok__TimeZone_2da2::new_1_Err__TemporalError(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_3a66 {
    pub base: __base_0_f6e5,
}

impl __dtor_3a66 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: Local_WasmModuleObject) -> Self {
        Self { base: __base_0_f6e5::new_0_Local_WasmModuleObject(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Local_Value) -> Self {
        Self { base: __base_0_f6e5::new_1_Local_Value(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_b5af {
    pub base: __base_0_0e5e,
}

impl __dtor_b5af {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut DelayedCounterUpdates_HistogramUpdate) -> Self {
        Self { base: __base_0_0e5e::new_0_HistogramUpdate(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(
        p1: in_place_index_t_2,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __base_0_0e5e::new_2_StatsCounterUpdate(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(
        p1: in_place_index_t_1,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __base_0_0e5e::new_1_TimedHistogramUpdate(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_8714 {
    pub base: __base_0_PageIterator_LargePageIterator,
}

impl __dtor_8714 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: PageIterator) -> Self {
        Self { base: __base_0_PageIterator_LargePageIterator::new_0_PageIterator(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) { (*this).base.__index = 255; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_a3f6 {
    pub base: __base_0_Zone_ptr_6c10,
}

impl __dtor_a3f6 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_90c1a(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __base_0_Zone_ptr_6c10::new_0_Zone_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_b33ba(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __base_0_Zone_ptr_6c10::new_0_Zone_ptr(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut AccountingAllocator) -> Self {
        Self { base: __base_0_Zone_ptr_6c10::new_1_AccountingAllocator_ptr(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_2aaa {
    pub base: __base_0_Wildcard_c059,
}

impl __dtor_2aaa {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_Assumption_Wildcard) -> Self {
        Self { base: __base_0_Wildcard_c059::new_0_Wildcard(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_2af7 {
    pub base: __variant_detail___base_0_Wildcard_Kind_Kind_ptr_44a82,
}

impl __dtor_2af7 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: ChangeOp_Kind) -> Self {
        Self { base: __variant_detail___base_0_Wildcard_Kind_Kind_ptr_44a82::new_1_Kind_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_43d5 {
    pub base: __base_0_Wildcard_bde9,
}

impl __dtor_43d5 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: RegisterRepresentation) -> Self {
        Self { base: __base_0_Wildcard_bde9::new_1_RegisterRepresentation_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_fd58 {
    pub base: __variant_detail___base_0_Wildcard_Kind_Kind_ptr_29888,
}

impl __dtor_fd58 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: detail_OptionMatch_Kind_Wildcard_b3c1e) -> Self {
        Self { base: __variant_detail___base_0_Wildcard_Kind_Kind_ptr_29888::new_0_Wildcard(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordBinopOp_Kind) -> Self {
        Self { base: __variant_detail___base_0_Wildcard_Kind_Kind_ptr_29888::new_2_Kind_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: WordBinopOp_Kind) -> Self {
        Self { base: __variant_detail___base_0_Wildcard_Kind_Kind_ptr_29888::new_1_Kind_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_5349 {
    pub base: __base_0_Wildcard_2a3e,
}

impl __dtor_5349 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_WordRepresentation_Wildcard) -> Self {
        Self { base: __base_0_Wildcard_2a3e::new_0_Wildcard(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordRepresentation) -> Self {
        Self { base: __base_0_Wildcard_2a3e::new_2_WordRepresentation_ptr_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: WordRepresentation) -> Self {
        Self { base: __base_0_Wildcard_2a3e::new_1_WordRepresentation_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_e008 {
    pub base: __base_0_Wildcard_aae4,
}

impl __dtor_e008 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Float32) -> Self {
        Self { base: __base_0_Wildcard_aae4::new_2_V_Float32_ptr_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_babf {
    pub base: __base_0_Wildcard_OpIndex_OpIndex_ptr,
}

impl __dtor_babf {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word) -> Self {
        Self { base: __base_0_Wildcard_OpIndex_OpIndex_ptr::new_2_V_Word_ptr_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_1f34 {
    pub base: __base_0_Wildcard_ec52,
}

impl __dtor_1f34 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: u32) -> Self {
        Self { base: __base_0_Wildcard_ec52::new_3_u32_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut V_Word32) -> Self {
        Self { base: __base_0_Wildcard_ec52::new_2_V_Word32_ptr_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_6ee9 {
    pub base: __base_0_Wildcard_3f23,
}

impl __dtor_6ee9 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word64) -> Self {
        Self { base: __base_0_Wildcard_3f23::new_2_V_Word64_ptr_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_f374 {
    pub base: __base_0_WasmValue_MessageTemplate,
}

impl __dtor_f374 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __base_0_WasmValue_MessageTemplate::new_0(p1) } }

    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t_0, p2: *mut WasmValue) -> Self {
        Self { base: __base_0_WasmValue_MessageTemplate::new_0_WasmValue(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: MessageTemplate) -> Self {
        Self { base: __base_0_WasmValue_MessageTemplate::new_1_MessageTemplate(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_9a8d___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_7ffd___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_e400___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_8d8c___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_37d9___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_208a___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_217f___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_9234___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_f6d5___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_92ab___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_5192___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_fdb0___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_2379___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_18ac___destroy_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_217f {
    pub base: __base_1_Ok__string_Err__TemporalError,
}

impl __dtor_217f {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_Ok__string_Err__TemporalError::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0, p2: *mut Ok__string) {
        __base_1_Ok__string_Err__TemporalError::ctor_0_Ok__string(
            this as *mut __base_1_Ok__string_Err__TemporalError,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_Ok__string_Err__TemporalError::valueless_by_exception(
            this as *const __base_1_Ok__string_Err__TemporalError,
        ) {
            __visitation___base::__visit_alt_Lambda_f239(&mut __dtor_217f___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_217f___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_Ok__string(this: *const Self, __alt: *mut __alt_0_Ok__string) {
        __alt_0_Ok__string::dtor(__alt);
    }
}

impl __dtor_217f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_Ok__string_Err__TemporalError::dtor(this as *mut __base_1_Ok__string_Err__TemporalError);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_e400 {
    pub base: __base_1_35f7,
}

impl __dtor_e400 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Duration) -> Self {
        Self { base: __base_1_35f7::new_0_Ok__unique_ptr_Duration(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_35f7::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_35f7::valueless_by_exception(this as *const __base_1_35f7) {
            __visitation___base::__visit_alt_Lambda_4822(&mut __dtor_e400___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_e400___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_Ok__unique_ptr_Duration(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_Duration) {
        __alt_0_Ok__unique_ptr_Duration::dtor(__alt);
    }
}

impl __dtor_e400 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_35f7::dtor(this as *mut __base_1_35f7);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_9a8d {
    pub base: __base_1_a0c7,
}

impl __dtor_9a8d {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Instant) -> Self {
        Self { base: __base_1_a0c7::new_0_Ok__unique_ptr_Instant(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_a0c7::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_a0c7::valueless_by_exception(this as *const __base_1_a0c7) {
            __visitation___base::__visit_alt_Lambda_ee18(&mut __dtor_9a8d___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_9a8d___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_Ok__unique_ptr_Instant(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_Instant) {
        __alt_0_Ok__unique_ptr_Instant::dtor(__alt);
    }
}

impl __dtor_9a8d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_a0c7::dtor(this as *mut __base_1_a0c7);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_7ffd {
    pub base: __base_1_6b92,
}

impl __dtor_7ffd {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDate) -> Self {
        Self { base: __base_1_6b92::new_0_Ok__unique_ptr_ParsedDate(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_6b92::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_6b92::valueless_by_exception(this as *const __base_1_6b92) {
            __visitation___base::__visit_alt_Lambda_4273(&mut __dtor_7ffd___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_7ffd___destroy_Lambda {
    #[inline]
    pub unsafe fn call_20eb(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_ParsedDate) {
        __alt_0_Ok__unique_ptr_ParsedDate::dtor(__alt);
    }
}

impl __dtor_7ffd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_6b92::dtor(this as *mut __base_1_6b92);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_8d8c {
    pub base: __base_1_ffd6,
}

impl __dtor_8d8c {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDateTime) -> Self {
        Self { base: __base_1_ffd6::new_0_Ok__unique_ptr_ParsedDateTime(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_ffd6::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_ffd6::valueless_by_exception(this as *const __base_1_ffd6) {
            __visitation___base::__visit_alt_Lambda_c24f(&mut __dtor_8d8c___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_8d8c___destroy_Lambda {
    #[inline]
    pub unsafe fn call_a1ef(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_ParsedDateTime) {
        __alt_0_Ok__unique_ptr_ParsedDateTime::dtor(__alt);
    }
}

impl __dtor_8d8c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_ffd6::dtor(this as *mut __base_1_ffd6);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_f6d5 {
    pub base: __base_1_3fdb,
}

impl __dtor_f6d5 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        Self { base: __base_1_3fdb::new_0_e15e(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_3fdb::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_3fdb::valueless_by_exception(this as *const __base_1_3fdb) {
            __visitation___base::__visit_alt_Lambda_cc0b(&mut __dtor_f6d5___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_f6d5___destroy_Lambda {
    #[inline]
    pub unsafe fn call_fbe5(this: *const Self, __alt: *mut __alt_0_cfa0) { __alt_0_cfa0::dtor(__alt); }
}

impl __dtor_f6d5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_3fdb::dtor(this as *mut __base_1_3fdb);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_2379 {
    pub base: __base_1_09c9,
}

impl __dtor_2379 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDate) -> Self {
        Self { base: __base_1_09c9::new_0_Ok__unique_ptr_PlainDate(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_09c9::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_09c9::valueless_by_exception(this as *const __base_1_09c9) {
            __visitation___base::__visit_alt_Lambda_d43a(&mut __dtor_2379___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_2379___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_Ok__unique_ptr_PlainDate(
        this: *const Self,
        __alt: *mut __alt_0_Ok__unique_ptr_PlainDate,
    ) {
        __alt_0_Ok__unique_ptr_PlainDate::dtor(__alt);
    }
}

impl __dtor_2379 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_09c9::dtor(this as *mut __base_1_09c9);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_fdb0 {
    pub base: __base_1_c10e,
}

impl __dtor_fdb0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDateTime) -> Self {
        Self { base: __base_1_c10e::new_0_Ok__unique_ptr_PlainDateTime(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_c10e::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_c10e::valueless_by_exception(this as *const __base_1_c10e) {
            __visitation___base::__visit_alt_Lambda_64f1(&mut __dtor_fdb0___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_fdb0___destroy_Lambda {
    #[inline]
    pub unsafe fn call_0f49(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_PlainDateTime) {
        __alt_0_Ok__unique_ptr_PlainDateTime::dtor(__alt);
    }
}

impl __dtor_fdb0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_c10e::dtor(this as *mut __base_1_c10e);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_18ac {
    pub base: __base_1_d2eb,
}

impl __dtor_18ac {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainMonthDay) -> Self {
        Self { base: __base_1_d2eb::new_0_Ok__unique_ptr_PlainMonthDay(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_d2eb::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_d2eb::valueless_by_exception(this as *const __base_1_d2eb) {
            __visitation___base::__visit_alt_Lambda_cfbc(&mut __dtor_18ac___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_18ac___destroy_Lambda {
    #[inline]
    pub unsafe fn call_3a14(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_PlainMonthDay) {
        __alt_0_Ok__unique_ptr_PlainMonthDay::dtor(__alt);
    }
}

impl __dtor_18ac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_d2eb::dtor(this as *mut __base_1_d2eb);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_5192 {
    pub base: __base_1_bf79,
}

impl __dtor_5192 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainTime) -> Self {
        Self { base: __base_1_bf79::new_0_Ok__unique_ptr_PlainTime(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_bf79::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_bf79::valueless_by_exception(this as *const __base_1_bf79) {
            __visitation___base::__visit_alt_Lambda_b73f(&mut __dtor_5192___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_5192___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_Ok__unique_ptr_PlainTime(
        this: *const Self,
        __alt: *mut __alt_0_Ok__unique_ptr_PlainTime,
    ) {
        __alt_0_Ok__unique_ptr_PlainTime::dtor(__alt);
    }
}

impl __dtor_5192 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_bf79::dtor(this as *mut __base_1_bf79);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_92ab {
    pub base: __base_1_bb6b,
}

impl __dtor_92ab {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainYearMonth) -> Self {
        Self { base: __base_1_bb6b::new_0_Ok__unique_ptr_PlainYearMonth(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_bb6b::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_bb6b::valueless_by_exception(this as *const __base_1_bb6b) {
            __visitation___base::__visit_alt_Lambda_772c(&mut __dtor_92ab___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_92ab___destroy_Lambda {
    #[inline]
    pub unsafe fn call_cd54(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_PlainYearMonth) {
        __alt_0_Ok__unique_ptr_PlainYearMonth::dtor(__alt);
    }
}

impl __dtor_92ab {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_bb6b::dtor(this as *mut __base_1_bb6b);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_208a {
    pub base: __base_1_022d,
}

impl __dtor_208a {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Provider) -> Self {
        Self { base: __base_1_022d::new_0_Ok__unique_ptr_Provider(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Err__monostate) -> Self {
        Self { base: __base_1_022d::new_1_Err__monostate(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_022d::valueless_by_exception(this as *const __base_1_022d) {
            __visitation___base::__visit_alt_Lambda_c6f7(&mut __dtor_208a___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_208a___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_Ok__unique_ptr_Provider(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_Provider) {
        __alt_0_Ok__unique_ptr_Provider::dtor(__alt);
    }
}

impl __dtor_208a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_022d::dtor(this as *mut __base_1_022d);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_9234 {
    pub base: __base_1_556e,
}

impl __dtor_9234 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ZonedDateTime) -> Self {
        Self { base: __base_1_556e::new_0_Ok__unique_ptr_ZonedDateTime(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_556e::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_556e::valueless_by_exception(this as *const __base_1_556e) {
            __visitation___base::__visit_alt_Lambda_f936(&mut __dtor_9234___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_9234___destroy_Lambda {
    #[inline]
    pub unsafe fn call_9faa(this: *const Self, __alt: *mut __alt_0_Ok__unique_ptr_ZonedDateTime) {
        __alt_0_Ok__unique_ptr_ZonedDateTime::dtor(__alt);
    }
}

impl __dtor_9234 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_556e::dtor(this as *mut __base_1_556e);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __dtor_37d9 {
    pub base: __base_1_5b56,
}

impl __dtor_37d9 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__OwnedRelativeTo) -> Self {
        Self { base: __base_1_5b56::new_0_Ok__OwnedRelativeTo(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __base_1_5b56::new_1_Err__TemporalError(p1, p2) }
    }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !__base_1_5b56::valueless_by_exception(this as *const __base_1_5b56) {
            __visitation___base::__visit_alt_Lambda_add2(&mut __dtor_37d9___destroy_Lambda { _empty: 0 }, this);
        }
        (*this).base.__index = 255;
    }
}

impl __dtor_37d9___destroy_Lambda {
    #[inline]
    pub unsafe fn call___alt_0_Ok__OwnedRelativeTo(this: *const Self, __alt: *mut __alt_0_Ok__OwnedRelativeTo) {
        __alt_0_Ok__OwnedRelativeTo::dtor(__alt);
    }
}

impl __dtor_37d9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__destroy(this);
        __base_1_5b56::dtor(this as *mut __base_1_5b56);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_e84a {
    pub base: __dtor_7feb,
}

impl __ctor_e84a {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i32) -> Self { Self { base: __dtor_7feb::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: pair_Register_ValueKind) -> Self {
        Self { base: __dtor_7feb::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_0a8e {
    pub base: __dtor_86c6,
}

impl __ctor_0a8e {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: monostate) -> Self { Self { base: __dtor_86c6::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: BinaryOperationHint) -> Self {
        Self { base: __dtor_86c6::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: CompareOperationHint) -> Self {
        Self { base: __dtor_86c6::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_e8c9 {
    pub base: __dtor_b9da,
}

impl __ctor_e8c9 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__bool) -> Self { Self { base: __dtor_b9da::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_b9da::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_5fef {
    pub base: __dtor_464b,
}

impl __ctor_5fef {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__f64) -> Self { Self { base: __dtor_464b::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_464b::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_7bf1 {
    pub base: __dtor_7316,
}

impl __ctor_7bf1 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__isize) -> Self { Self { base: __dtor_7316::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_7316::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_5f97 {
    pub base: __dtor_58f4,
}

impl __ctor_5f97 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__i8) -> Self { Self { base: __dtor_58f4::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_58f4::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_813a {
    pub base: __dtor_217f,
}

impl __ctor_813a {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_217f::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0, p2: *mut Ok__string) {
        __dtor_217f::ctor(this as *mut __dtor_217f, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_217f::dtor(this as *mut __dtor_217f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_4f4a {
    pub base: __dtor_e400,
}

impl __ctor_4f4a {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Duration) -> Self {
        Self { base: __dtor_e400::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_e400::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_e400::dtor(this as *mut __dtor_e400); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_4642 {
    pub base: __dtor_9a8d,
}

impl __ctor_4642 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Instant) -> Self {
        Self { base: __dtor_9a8d::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_9a8d::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_9a8d::dtor(this as *mut __dtor_9a8d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_36f9 {
    pub base: __dtor_7ffd,
}

impl __ctor_36f9 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDate) -> Self {
        Self { base: __dtor_7ffd::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_7ffd::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_7ffd::dtor(this as *mut __dtor_7ffd); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_1e52 {
    pub base: __dtor_8d8c,
}

impl __ctor_1e52 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDateTime) -> Self {
        Self { base: __dtor_8d8c::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_8d8c::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_8d8c::dtor(this as *mut __dtor_8d8c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_0600 {
    pub base: __dtor_f6d5,
}

impl __ctor_0600 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        Self { base: __dtor_f6d5::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_f6d5::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_f6d5::dtor(this as *mut __dtor_f6d5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_3766 {
    pub base: __dtor_2379,
}

impl __ctor_3766 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDate) -> Self {
        Self { base: __dtor_2379::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_2379::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_2379::dtor(this as *mut __dtor_2379); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_1237 {
    pub base: __dtor_fdb0,
}

impl __ctor_1237 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDateTime) -> Self {
        Self { base: __dtor_fdb0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_fdb0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_fdb0::dtor(this as *mut __dtor_fdb0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_c68e {
    pub base: __dtor_18ac,
}

impl __ctor_c68e {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainMonthDay) -> Self {
        Self { base: __dtor_18ac::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_18ac::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_18ac::dtor(this as *mut __dtor_18ac); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_c7d5 {
    pub base: __dtor_5192,
}

impl __ctor_c7d5 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainTime) -> Self {
        Self { base: __dtor_5192::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_5192::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_5192::dtor(this as *mut __dtor_5192); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_d792 {
    pub base: __dtor_92ab,
}

impl __ctor_d792 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainYearMonth) -> Self {
        Self { base: __dtor_92ab::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_92ab::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_92ab::dtor(this as *mut __dtor_92ab); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_b216 {
    pub base: __dtor_208a,
}

impl __ctor_b216 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Provider) -> Self {
        Self { base: __dtor_208a::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Err__monostate) -> Self { Self { base: __dtor_208a::new(p1, p2) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_208a::dtor(this as *mut __dtor_208a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_e722 {
    pub base: __dtor_9234,
}

impl __ctor_e722 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ZonedDateTime) -> Self {
        Self { base: __dtor_9234::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_9234::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_9234::dtor(this as *mut __dtor_9234); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_3396 {
    pub base: __dtor_37d9,
}

impl __ctor_3396 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__OwnedRelativeTo) -> Self {
        Self { base: __dtor_37d9::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_37d9::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __dtor_37d9::dtor(this as *mut __dtor_37d9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_bda7 {
    pub base: __dtor_e2b1,
}

impl __ctor_bda7 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut Ok__TimeZone) -> Self { Self { base: __dtor_e2b1::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __dtor_e2b1::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_687d {
    pub base: __dtor_3a66,
}

impl __ctor_687d {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: Local_WasmModuleObject) -> Self {
        Self { base: __dtor_3a66::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Local_Value) -> Self { Self { base: __dtor_3a66::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_acfb {
    pub base: __dtor_b5af,
}

impl __ctor_acfb {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut DelayedCounterUpdates_HistogramUpdate) -> Self {
        Self { base: __dtor_b5af::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(
        p1: in_place_index_t_2,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __dtor_b5af::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(
        p1: in_place_index_t_1,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __dtor_b5af::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_caa6 {
    pub base: __dtor_8714,
}

impl __ctor_caa6 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: PageIterator) -> Self { Self { base: __dtor_8714::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_77fc {
    pub base: __dtor_a3f6,
}

impl __ctor_77fc {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_cdd62(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __dtor_a3f6::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_90c1a(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_f87b4(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __dtor_a3f6::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_b33ba(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut AccountingAllocator) -> Self {
        Self { base: __dtor_a3f6::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_841b {
    pub base: __dtor_2aaa,
}

impl __ctor_841b {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_Assumption_Wildcard) -> Self {
        Self { base: __dtor_2aaa::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___ctor___traits_Wildcard_Kind_Kind_ptr_4e750 {
    pub base: __dtor_2af7,
}

impl __variant_detail___ctor___traits_Wildcard_Kind_Kind_ptr_4e750 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: ChangeOp_Kind) -> Self { Self { base: __dtor_2af7::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_6cf9 {
    pub base: __dtor_43d5,
}

impl __ctor_6cf9 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: RegisterRepresentation) -> Self {
        Self { base: __dtor_43d5::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___ctor___traits_Wildcard_Kind_Kind_ptr_8f656 {
    pub base: __dtor_fd58,
}

impl __variant_detail___ctor___traits_Wildcard_Kind_Kind_ptr_8f656 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: detail_OptionMatch_Kind_Wildcard_b3c1e) -> Self {
        Self { base: __dtor_fd58::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordBinopOp_Kind) -> Self {
        Self { base: __dtor_fd58::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: WordBinopOp_Kind) -> Self { Self { base: __dtor_fd58::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_379e {
    pub base: __dtor_5349,
}

impl __ctor_379e {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_WordRepresentation_Wildcard) -> Self {
        Self { base: __dtor_5349::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordRepresentation) -> Self {
        Self { base: __dtor_5349::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: WordRepresentation) -> Self {
        Self { base: __dtor_5349::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_ab48 {
    pub base: __dtor_e008,
}

impl __ctor_ab48 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Float32) -> Self { Self { base: __dtor_e008::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_774b {
    pub base: __dtor_babf,
}

impl __ctor_774b {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word) -> Self { Self { base: __dtor_babf::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_35ce {
    pub base: __dtor_1f34,
}

impl __ctor_35ce {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: u32) -> Self { Self { base: __dtor_1f34::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut V_Word32) -> Self {
        Self { base: __dtor_1f34::new_in_place_index_t_2(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_b541 {
    pub base: __dtor_6ee9,
}

impl __ctor_b541 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word64) -> Self { Self { base: __dtor_6ee9::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __ctor_df3d {
    pub base: __dtor_f374,
}

impl __ctor_df3d {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __dtor_f374::new(p1) } }

    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t_0, p2: *mut WasmValue) -> Self {
        Self { base: __dtor_f374::new_WasmValue_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: MessageTemplate) -> Self {
        Self { base: __dtor_f374::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_01f4 {
    pub base: __ctor_e84a,
}

impl __move_constructor_01f4 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i32) -> Self { Self { base: __ctor_e84a::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: pair_Register_ValueKind) -> Self {
        Self { base: __ctor_e84a::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_128e {
    pub base: __ctor_0a8e,
}

impl __move_constructor_128e {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: monostate) -> Self { Self { base: __ctor_0a8e::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: BinaryOperationHint) -> Self {
        Self { base: __ctor_0a8e::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: CompareOperationHint) -> Self {
        Self { base: __ctor_0a8e::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_8af9 {
    pub base: __ctor_e8c9,
}

impl __move_constructor_8af9 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__bool) -> Self { Self { base: __ctor_e8c9::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_e8c9::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_7a5a {
    pub base: __ctor_5fef,
}

impl __move_constructor_7a5a {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__f64) -> Self { Self { base: __ctor_5fef::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_5fef::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_9b0b {
    pub base: __ctor_7bf1,
}

impl __move_constructor_9b0b {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__isize) -> Self { Self { base: __ctor_7bf1::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_7bf1::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_5553 {
    pub base: __ctor_5f97,
}

impl __move_constructor_5553 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__i8) -> Self { Self { base: __ctor_5f97::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_5f97::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_45ac {
    pub base: __ctor_bda7,
}

impl __move_constructor_45ac {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut Ok__TimeZone) -> Self { Self { base: __ctor_bda7::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_bda7::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_6910 {
    pub base: __ctor_687d,
}

impl __move_constructor_6910 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: Local_WasmModuleObject) -> Self {
        Self { base: __ctor_687d::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Local_Value) -> Self { Self { base: __ctor_687d::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_b4fc {
    pub base: __ctor_acfb,
}

impl __move_constructor_b4fc {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut DelayedCounterUpdates_HistogramUpdate) -> Self {
        Self { base: __ctor_acfb::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(
        p1: in_place_index_t_2,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __ctor_acfb::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(
        p1: in_place_index_t_1,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __ctor_acfb::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_f009 {
    pub base: __ctor_caa6,
}

impl __move_constructor_f009 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: PageIterator) -> Self { Self { base: __ctor_caa6::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_db77 {
    pub base: __ctor_77fc,
}

impl __move_constructor_db77 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_efe80(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __ctor_77fc::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_cdd62(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_0f062(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __ctor_77fc::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_f87b4(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut AccountingAllocator) -> Self {
        Self { base: __ctor_77fc::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_8481 {
    pub base: __ctor_841b,
}

impl __move_constructor_8481 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_Assumption_Wildcard) -> Self {
        Self { base: __ctor_841b::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_d7f8 {
    pub base: __variant_detail___ctor___traits_Wildcard_Kind_Kind_ptr_4e750,
}

impl __move_constructor_d7f8 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: ChangeOp_Kind) -> Self {
        Self { base: __variant_detail___ctor___traits_Wildcard_Kind_Kind_ptr_4e750::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_6060 {
    pub base: __ctor_6cf9,
}

impl __move_constructor_6060 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: RegisterRepresentation) -> Self {
        Self { base: __ctor_6cf9::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_9ca1 {
    pub base: __variant_detail___ctor___traits_Wildcard_Kind_Kind_ptr_8f656,
}

impl __move_constructor_9ca1 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: detail_OptionMatch_Kind_Wildcard_b3c1e) -> Self {
        Self { base: __variant_detail___ctor___traits_Wildcard_Kind_Kind_ptr_8f656::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordBinopOp_Kind) -> Self {
        Self { base: __variant_detail___ctor___traits_Wildcard_Kind_Kind_ptr_8f656::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: WordBinopOp_Kind) -> Self {
        Self { base: __variant_detail___ctor___traits_Wildcard_Kind_Kind_ptr_8f656::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_d235 {
    pub base: __ctor_379e,
}

impl __move_constructor_d235 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_WordRepresentation_Wildcard) -> Self {
        Self { base: __ctor_379e::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordRepresentation) -> Self {
        Self { base: __ctor_379e::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: WordRepresentation) -> Self {
        Self { base: __ctor_379e::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_442c {
    pub base: __ctor_ab48,
}

impl __move_constructor_442c {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Float32) -> Self { Self { base: __ctor_ab48::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_256a {
    pub base: __ctor_774b,
}

impl __move_constructor_256a {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word) -> Self { Self { base: __ctor_774b::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_0785 {
    pub base: __ctor_35ce,
}

impl __move_constructor_0785 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: u32) -> Self { Self { base: __ctor_35ce::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut V_Word32) -> Self {
        Self { base: __ctor_35ce::new_in_place_index_t_2(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_da57 {
    pub base: __ctor_b541,
}

impl __move_constructor_da57 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word64) -> Self { Self { base: __ctor_b541::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_089a {
    pub base: __ctor_df3d,
}

impl __move_constructor_089a {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __ctor_df3d::new(p1) } }

    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t_0, p2: *mut WasmValue) -> Self {
        Self { base: __ctor_df3d::new_WasmValue_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: MessageTemplate) -> Self {
        Self { base: __ctor_df3d::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_6043 {
    pub base: __ctor_813a,
}

impl __move_constructor_6043 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_813a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0, p2: *mut Ok__string) {
        __ctor_813a::ctor(this as *mut __ctor_813a, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_813a::dtor(this as *mut __ctor_813a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_456b {
    pub base: __ctor_4f4a,
}

impl __move_constructor_456b {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Duration) -> Self {
        Self { base: __ctor_4f4a::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_4f4a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_4f4a::dtor(this as *mut __ctor_4f4a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_5e49 {
    pub base: __ctor_4642,
}

impl __move_constructor_5e49 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Instant) -> Self {
        Self { base: __ctor_4642::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_4642::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_4642::dtor(this as *mut __ctor_4642); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_fdc9 {
    pub base: __ctor_36f9,
}

impl __move_constructor_fdc9 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDate) -> Self {
        Self { base: __ctor_36f9::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_36f9::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_36f9::dtor(this as *mut __ctor_36f9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_055b {
    pub base: __ctor_1e52,
}

impl __move_constructor_055b {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDateTime) -> Self {
        Self { base: __ctor_1e52::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_1e52::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_1e52::dtor(this as *mut __ctor_1e52); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_8a63 {
    pub base: __ctor_0600,
}

impl __move_constructor_8a63 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        Self { base: __ctor_0600::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_0600::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_0600::dtor(this as *mut __ctor_0600); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_c1d5 {
    pub base: __ctor_3766,
}

impl __move_constructor_c1d5 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDate) -> Self {
        Self { base: __ctor_3766::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_3766::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_3766::dtor(this as *mut __ctor_3766); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_f68b {
    pub base: __ctor_1237,
}

impl __move_constructor_f68b {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDateTime) -> Self {
        Self { base: __ctor_1237::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_1237::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_1237::dtor(this as *mut __ctor_1237); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_3432 {
    pub base: __ctor_c68e,
}

impl __move_constructor_3432 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainMonthDay) -> Self {
        Self { base: __ctor_c68e::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_c68e::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_c68e::dtor(this as *mut __ctor_c68e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_de25 {
    pub base: __ctor_c7d5,
}

impl __move_constructor_de25 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainTime) -> Self {
        Self { base: __ctor_c7d5::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_c7d5::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_c7d5::dtor(this as *mut __ctor_c7d5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_7a85 {
    pub base: __ctor_d792,
}

impl __move_constructor_7a85 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainYearMonth) -> Self {
        Self { base: __ctor_d792::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_d792::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_d792::dtor(this as *mut __ctor_d792); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_55cd {
    pub base: __ctor_b216,
}

impl __move_constructor_55cd {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Provider) -> Self {
        Self { base: __ctor_b216::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Err__monostate) -> Self { Self { base: __ctor_b216::new(p1, p2) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_b216::dtor(this as *mut __ctor_b216); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_4179 {
    pub base: __ctor_e722,
}

impl __move_constructor_4179 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ZonedDateTime) -> Self {
        Self { base: __ctor_e722::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_e722::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_e722::dtor(this as *mut __ctor_e722); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_constructor_0721 {
    pub base: __ctor_3396,
}

impl __move_constructor_0721 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__OwnedRelativeTo) -> Self {
        Self { base: __ctor_3396::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __ctor_3396::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __ctor_3396::dtor(this as *mut __ctor_3396); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_77ba {
    pub base: __move_constructor_01f4,
}

impl __copy_constructor_77ba {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i32) -> Self { Self { base: __move_constructor_01f4::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: pair_Register_ValueKind) -> Self {
        Self { base: __move_constructor_01f4::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_5452 {
    pub base: __move_constructor_128e,
}

impl __copy_constructor_5452 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __move_constructor_128e::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: BinaryOperationHint) -> Self {
        Self { base: __move_constructor_128e::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: CompareOperationHint) -> Self {
        Self { base: __move_constructor_128e::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_9c38 {
    pub base: __move_constructor_8af9,
}

impl __copy_constructor_9c38 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__bool) -> Self {
        Self { base: __move_constructor_8af9::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_8af9::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_e05d {
    pub base: __move_constructor_7a5a,
}

impl __copy_constructor_e05d {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__f64) -> Self {
        Self { base: __move_constructor_7a5a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_7a5a::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_7367 {
    pub base: __move_constructor_9b0b,
}

impl __copy_constructor_7367 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__isize) -> Self {
        Self { base: __move_constructor_9b0b::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_9b0b::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_5dbe {
    pub base: __move_constructor_5553,
}

impl __copy_constructor_5dbe {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__i8) -> Self {
        Self { base: __move_constructor_5553::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_5553::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_88fa {
    pub base: __move_constructor_45ac,
}

impl __copy_constructor_88fa {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut Ok__TimeZone) -> Self {
        Self { base: __move_constructor_45ac::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_45ac::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_802b {
    pub base: __move_constructor_6910,
}

impl __copy_constructor_802b {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: Local_WasmModuleObject) -> Self {
        Self { base: __move_constructor_6910::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Local_Value) -> Self {
        Self { base: __move_constructor_6910::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_d18e {
    pub base: __move_constructor_b4fc,
}

impl __copy_constructor_d18e {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut DelayedCounterUpdates_HistogramUpdate) -> Self {
        Self { base: __move_constructor_b4fc::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(
        p1: in_place_index_t_2,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __move_constructor_b4fc::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(
        p1: in_place_index_t_1,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __move_constructor_b4fc::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_ad59 {
    pub base: __move_constructor_f009,
}

impl __copy_constructor_ad59 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: PageIterator) -> Self {
        Self { base: __move_constructor_f009::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_e795 {
    pub base: __move_constructor_db77,
}

impl __copy_constructor_e795 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_3c024(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __move_constructor_db77::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_0f062(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_729ed(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __move_constructor_db77::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_efe80(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut AccountingAllocator) -> Self {
        Self { base: __move_constructor_db77::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_8fc6 {
    pub base: __move_constructor_8481,
}

impl __copy_constructor_8fc6 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_Assumption_Wildcard) -> Self {
        Self { base: __move_constructor_8481::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_232e {
    pub base: __move_constructor_d7f8,
}

impl __copy_constructor_232e {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: ChangeOp_Kind) -> Self {
        Self { base: __move_constructor_d7f8::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_d281 {
    pub base: __move_constructor_6060,
}

impl __copy_constructor_d281 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: RegisterRepresentation) -> Self {
        Self { base: __move_constructor_6060::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_cc44 {
    pub base: __move_constructor_9ca1,
}

impl __copy_constructor_cc44 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: detail_OptionMatch_Kind_Wildcard_b3c1e) -> Self {
        Self { base: __move_constructor_9ca1::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordBinopOp_Kind) -> Self {
        Self { base: __move_constructor_9ca1::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: WordBinopOp_Kind) -> Self {
        Self { base: __move_constructor_9ca1::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_663a {
    pub base: __move_constructor_d235,
}

impl __copy_constructor_663a {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_WordRepresentation_Wildcard) -> Self {
        Self { base: __move_constructor_d235::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordRepresentation) -> Self {
        Self { base: __move_constructor_d235::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: WordRepresentation) -> Self {
        Self { base: __move_constructor_d235::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_f24e {
    pub base: __move_constructor_442c,
}

impl __copy_constructor_f24e {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Float32) -> Self {
        Self { base: __move_constructor_442c::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_1048 {
    pub base: __move_constructor_256a,
}

impl __copy_constructor_1048 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word) -> Self {
        Self { base: __move_constructor_256a::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_7e9c {
    pub base: __move_constructor_0785,
}

impl __copy_constructor_7e9c {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: u32) -> Self { Self { base: __move_constructor_0785::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut V_Word32) -> Self {
        Self { base: __move_constructor_0785::new_in_place_index_t_2(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_db47 {
    pub base: __move_constructor_da57,
}

impl __copy_constructor_db47 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word64) -> Self {
        Self { base: __move_constructor_da57::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_87c6 {
    pub base: __move_constructor_089a,
}

impl __copy_constructor_87c6 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __move_constructor_089a::new(p1) } }

    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t_0, p2: *mut WasmValue) -> Self {
        Self { base: __move_constructor_089a::new_WasmValue_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: MessageTemplate) -> Self {
        Self { base: __move_constructor_089a::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_5f51 {
    pub base: __move_constructor_6043,
}

impl __copy_constructor_5f51 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_6043::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0, p2: *mut Ok__string) {
        __move_constructor_6043::ctor(this as *mut __move_constructor_6043, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_6043::dtor(this as *mut __move_constructor_6043); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_14cc {
    pub base: __move_constructor_456b,
}

impl __copy_constructor_14cc {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Duration) -> Self {
        Self { base: __move_constructor_456b::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_456b::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_456b::dtor(this as *mut __move_constructor_456b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_d304 {
    pub base: __move_constructor_5e49,
}

impl __copy_constructor_d304 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Instant) -> Self {
        Self { base: __move_constructor_5e49::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_5e49::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_5e49::dtor(this as *mut __move_constructor_5e49); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_769e {
    pub base: __move_constructor_fdc9,
}

impl __copy_constructor_769e {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDate) -> Self {
        Self { base: __move_constructor_fdc9::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_fdc9::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_fdc9::dtor(this as *mut __move_constructor_fdc9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_bab8 {
    pub base: __move_constructor_055b,
}

impl __copy_constructor_bab8 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDateTime) -> Self {
        Self { base: __move_constructor_055b::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_055b::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_055b::dtor(this as *mut __move_constructor_055b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_f2b8 {
    pub base: __move_constructor_8a63,
}

impl __copy_constructor_f2b8 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        Self { base: __move_constructor_8a63::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_8a63::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_8a63::dtor(this as *mut __move_constructor_8a63); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_9a33 {
    pub base: __move_constructor_c1d5,
}

impl __copy_constructor_9a33 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDate) -> Self {
        Self { base: __move_constructor_c1d5::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_c1d5::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_c1d5::dtor(this as *mut __move_constructor_c1d5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_ebad {
    pub base: __move_constructor_f68b,
}

impl __copy_constructor_ebad {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDateTime) -> Self {
        Self { base: __move_constructor_f68b::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_f68b::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_f68b::dtor(this as *mut __move_constructor_f68b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_64d0 {
    pub base: __move_constructor_3432,
}

impl __copy_constructor_64d0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainMonthDay) -> Self {
        Self { base: __move_constructor_3432::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_3432::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_3432::dtor(this as *mut __move_constructor_3432); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_314f {
    pub base: __move_constructor_de25,
}

impl __copy_constructor_314f {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainTime) -> Self {
        Self { base: __move_constructor_de25::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_de25::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_de25::dtor(this as *mut __move_constructor_de25); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_eb8a {
    pub base: __move_constructor_7a85,
}

impl __copy_constructor_eb8a {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainYearMonth) -> Self {
        Self { base: __move_constructor_7a85::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_7a85::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_7a85::dtor(this as *mut __move_constructor_7a85); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_8ab7 {
    pub base: __move_constructor_55cd,
}

impl __copy_constructor_8ab7 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Provider) -> Self {
        Self { base: __move_constructor_55cd::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Err__monostate) -> Self {
        Self { base: __move_constructor_55cd::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_55cd::dtor(this as *mut __move_constructor_55cd); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_b12f {
    pub base: __move_constructor_4179,
}

impl __copy_constructor_b12f {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ZonedDateTime) -> Self {
        Self { base: __move_constructor_4179::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_4179::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_4179::dtor(this as *mut __move_constructor_4179); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_constructor_2b9b {
    pub base: __move_constructor_0721,
}

impl __copy_constructor_2b9b {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__OwnedRelativeTo) -> Self {
        Self { base: __move_constructor_0721::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_constructor_0721::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_constructor_0721::dtor(this as *mut __move_constructor_0721); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_0413 {
    pub base: __copy_constructor_77ba,
}

impl __assignment_0413 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i32) -> Self { Self { base: __copy_constructor_77ba::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: pair_Register_ValueKind) -> Self {
        Self { base: __copy_constructor_77ba::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_ff10 {
    pub base: __copy_constructor_5452,
}

impl __assignment_ff10 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __copy_constructor_5452::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: BinaryOperationHint) -> Self {
        Self { base: __copy_constructor_5452::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: CompareOperationHint) -> Self {
        Self { base: __copy_constructor_5452::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_309b {
    pub base: __copy_constructor_9c38,
}

impl __assignment_309b {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__bool) -> Self {
        Self { base: __copy_constructor_9c38::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_9c38::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_a099 {
    pub base: __copy_constructor_e05d,
}

impl __assignment_a099 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__f64) -> Self {
        Self { base: __copy_constructor_e05d::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_e05d::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_2538 {
    pub base: __copy_constructor_7367,
}

impl __assignment_2538 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__isize) -> Self {
        Self { base: __copy_constructor_7367::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_7367::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_b013 {
    pub base: __copy_constructor_5dbe,
}

impl __assignment_b013 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__i8) -> Self {
        Self { base: __copy_constructor_5dbe::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_5dbe::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_2475 {
    pub base: __copy_constructor_5f51,
}

impl __assignment_2475 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_5f51::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0, p2: *mut Ok__string) {
        __copy_constructor_5f51::ctor(this as *mut __copy_constructor_5f51, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_5f51::dtor(this as *mut __copy_constructor_5f51); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_8b40 {
    pub base: __copy_constructor_14cc,
}

impl __assignment_8b40 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Duration) -> Self {
        Self { base: __copy_constructor_14cc::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_14cc::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_14cc::dtor(this as *mut __copy_constructor_14cc); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_0b5b {
    pub base: __copy_constructor_d304,
}

impl __assignment_0b5b {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Instant) -> Self {
        Self { base: __copy_constructor_d304::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_d304::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_d304::dtor(this as *mut __copy_constructor_d304); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_2563 {
    pub base: __copy_constructor_769e,
}

impl __assignment_2563 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDate) -> Self {
        Self { base: __copy_constructor_769e::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_769e::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_769e::dtor(this as *mut __copy_constructor_769e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_4e80 {
    pub base: __copy_constructor_bab8,
}

impl __assignment_4e80 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDateTime) -> Self {
        Self { base: __copy_constructor_bab8::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_bab8::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_bab8::dtor(this as *mut __copy_constructor_bab8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_e391 {
    pub base: __copy_constructor_f2b8,
}

impl __assignment_e391 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        Self { base: __copy_constructor_f2b8::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_f2b8::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_f2b8::dtor(this as *mut __copy_constructor_f2b8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_b3ba {
    pub base: __copy_constructor_9a33,
}

impl __assignment_b3ba {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDate) -> Self {
        Self { base: __copy_constructor_9a33::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_9a33::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_9a33::dtor(this as *mut __copy_constructor_9a33); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_fa22 {
    pub base: __copy_constructor_ebad,
}

impl __assignment_fa22 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDateTime) -> Self {
        Self { base: __copy_constructor_ebad::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_ebad::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_ebad::dtor(this as *mut __copy_constructor_ebad); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_b754 {
    pub base: __copy_constructor_64d0,
}

impl __assignment_b754 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainMonthDay) -> Self {
        Self { base: __copy_constructor_64d0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_64d0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_64d0::dtor(this as *mut __copy_constructor_64d0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_9978 {
    pub base: __copy_constructor_314f,
}

impl __assignment_9978 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainTime) -> Self {
        Self { base: __copy_constructor_314f::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_314f::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_314f::dtor(this as *mut __copy_constructor_314f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_f951 {
    pub base: __copy_constructor_eb8a,
}

impl __assignment_f951 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainYearMonth) -> Self {
        Self { base: __copy_constructor_eb8a::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_eb8a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_eb8a::dtor(this as *mut __copy_constructor_eb8a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_09fe {
    pub base: __copy_constructor_8ab7,
}

impl __assignment_09fe {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Provider) -> Self {
        Self { base: __copy_constructor_8ab7::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Err__monostate) -> Self {
        Self { base: __copy_constructor_8ab7::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_8ab7::dtor(this as *mut __copy_constructor_8ab7); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_e315 {
    pub base: __copy_constructor_b12f,
}

impl __assignment_e315 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ZonedDateTime) -> Self {
        Self { base: __copy_constructor_b12f::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_b12f::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_b12f::dtor(this as *mut __copy_constructor_b12f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_b8be {
    pub base: __copy_constructor_2b9b,
}

impl __assignment_b8be {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__OwnedRelativeTo) -> Self {
        Self { base: __copy_constructor_2b9b::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_2b9b::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_constructor_2b9b::dtor(this as *mut __copy_constructor_2b9b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_bb96 {
    pub base: __copy_constructor_88fa,
}

impl __assignment_bb96 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut Ok__TimeZone) -> Self {
        Self { base: __copy_constructor_88fa::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_constructor_88fa::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_3afe {
    pub base: __copy_constructor_802b,
}

impl __assignment_3afe {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: Local_WasmModuleObject) -> Self {
        Self { base: __copy_constructor_802b::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Local_Value) -> Self {
        Self { base: __copy_constructor_802b::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_9dfd {
    pub base: __copy_constructor_d18e,
}

impl __assignment_9dfd {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut DelayedCounterUpdates_HistogramUpdate) -> Self {
        Self { base: __copy_constructor_d18e::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(
        p1: in_place_index_t_2,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __copy_constructor_d18e::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(
        p1: in_place_index_t_1,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __copy_constructor_d18e::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_6f48 {
    pub base: __copy_constructor_ad59,
}

impl __assignment_6f48 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: PageIterator) -> Self {
        Self { base: __copy_constructor_ad59::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_3edc {
    pub base: __copy_constructor_e795,
}

impl __assignment_3edc {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_a2133(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __copy_constructor_e795::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_3c024(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_065b1(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __copy_constructor_e795::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_729ed(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut AccountingAllocator) -> Self {
        Self { base: __copy_constructor_e795::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_2e2c {
    pub base: __copy_constructor_8fc6,
}

impl __assignment_2e2c {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_Assumption_Wildcard) -> Self {
        Self { base: __copy_constructor_8fc6::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___assignment___traits_Wildcard_Kind_Kind_ptr_4f597 {
    pub base: __copy_constructor_232e,
}

impl __variant_detail___assignment___traits_Wildcard_Kind_Kind_ptr_4f597 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: ChangeOp_Kind) -> Self {
        Self { base: __copy_constructor_232e::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_6a21 {
    pub base: __copy_constructor_d281,
}

impl __assignment_6a21 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: RegisterRepresentation) -> Self {
        Self { base: __copy_constructor_d281::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___assignment___traits_Wildcard_Kind_Kind_ptr_a787c {
    pub base: __copy_constructor_cc44,
}

impl __variant_detail___assignment___traits_Wildcard_Kind_Kind_ptr_a787c {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: detail_OptionMatch_Kind_Wildcard_b3c1e) -> Self {
        Self { base: __copy_constructor_cc44::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordBinopOp_Kind) -> Self {
        Self { base: __copy_constructor_cc44::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: WordBinopOp_Kind) -> Self {
        Self { base: __copy_constructor_cc44::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_31db {
    pub base: __copy_constructor_663a,
}

impl __assignment_31db {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_WordRepresentation_Wildcard) -> Self {
        Self { base: __copy_constructor_663a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordRepresentation) -> Self {
        Self { base: __copy_constructor_663a::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: WordRepresentation) -> Self {
        Self { base: __copy_constructor_663a::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_23a8 {
    pub base: __copy_constructor_f24e,
}

impl __assignment_23a8 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Float32) -> Self {
        Self { base: __copy_constructor_f24e::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_4bea {
    pub base: __copy_constructor_1048,
}

impl __assignment_4bea {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word) -> Self {
        Self { base: __copy_constructor_1048::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_733d {
    pub base: __copy_constructor_7e9c,
}

impl __assignment_733d {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: u32) -> Self { Self { base: __copy_constructor_7e9c::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut V_Word32) -> Self {
        Self { base: __copy_constructor_7e9c::new_in_place_index_t_2(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_2aee {
    pub base: __copy_constructor_db47,
}

impl __assignment_2aee {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word64) -> Self {
        Self { base: __copy_constructor_db47::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __assignment_5d3f {
    pub base: __copy_constructor_87c6,
}

impl __assignment_5d3f {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __copy_constructor_87c6::new(p1) } }

    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t_0, p2: *mut WasmValue) -> Self {
        Self { base: __copy_constructor_87c6::new_WasmValue_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: MessageTemplate) -> Self {
        Self { base: __copy_constructor_87c6::new_in_place_index_t_1(p1, p2) }
    }
}

impl __assignment_6f48 {
    #[inline]
    pub unsafe fn __emplace_0_PageIterator(this: *mut Self, __args: *mut PageIterator) -> *mut PageIterator {
        __dtor_8714::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_46ee(&raw mut (*this).base.base.base.base.base.__data, in_place_index_0, *__args);
        (*this).base.base.base.base.base.__index = 0;
        &raw mut (*__access___base::__get_alt_0_6a5d(this)).__value
    }

    #[inline]
    pub unsafe fn __emplace_1_LargePageIterator(
        this: *mut Self,
        __args: *mut LargePageIterator,
    ) -> *mut LargePageIterator {
        __dtor_8714::__destroy(&raw mut (*this).base.base.base.base);
        __construct_at_223d(&raw mut (*this).base.base.base.base.base.__data, in_place_index_1, *__args);
        (*this).base.base.base.base.base.__index = 1;
        &raw mut (*__access___base::__get_alt_1_d210(this)).__value
    }

    #[inline]
    pub unsafe fn __assign_alt_0_PageIterator_PageIterator(
        this: *mut Self,
        __a: *mut __alt_0_PageIterator,
        __arg: *mut PageIterator,
    ) {
        if (*this).base.base.base.base.base.index() == 0 {
            (*__a).__value = *__arg;
        } else {
            Self::__emplace_0_PageIterator(this, __arg);
        }
    }

    #[inline]
    pub unsafe fn __assign_alt_1_597c(
        this: *mut Self,
        __a: *mut __alt_1_LargePageIterator,
        __arg: *mut LargePageIterator,
    ) {
        if (*this).base.base.base.base.base.index() == 1 {
            (*__a).__value = *__arg;
        } else {
            Self::__emplace_1_LargePageIterator(this, __arg);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_ece0 {
    pub base: __assignment_ff10,
}

impl __move_assignment_ece0 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: monostate) -> Self { Self { base: __assignment_ff10::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: BinaryOperationHint) -> Self {
        Self { base: __assignment_ff10::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: CompareOperationHint) -> Self {
        Self { base: __assignment_ff10::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_2c7a {
    pub base: __assignment_309b,
}

impl __move_assignment_2c7a {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__bool) -> Self { Self { base: __assignment_309b::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_309b::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_fc3c {
    pub base: __assignment_a099,
}

impl __move_assignment_fc3c {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__f64) -> Self { Self { base: __assignment_a099::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_a099::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_1b45 {
    pub base: __assignment_2538,
}

impl __move_assignment_1b45 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__isize) -> Self { Self { base: __assignment_2538::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_2538::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_d51a {
    pub base: __assignment_b013,
}

impl __move_assignment_d51a {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__i8) -> Self { Self { base: __assignment_b013::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_b013::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_a15c {
    pub base: __assignment_bb96,
}

impl __move_assignment_a15c {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut Ok__TimeZone) -> Self {
        Self { base: __assignment_bb96::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_bb96::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_ec5b {
    pub base: __assignment_3afe,
}

impl __move_assignment_ec5b {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: Local_WasmModuleObject) -> Self {
        Self { base: __assignment_3afe::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Local_Value) -> Self { Self { base: __assignment_3afe::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_586b {
    pub base: __assignment_9dfd,
}

impl __move_assignment_586b {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut DelayedCounterUpdates_HistogramUpdate) -> Self {
        Self { base: __assignment_9dfd::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(
        p1: in_place_index_t_2,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __assignment_9dfd::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(
        p1: in_place_index_t_1,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __assignment_9dfd::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_2282 {
    pub base: __assignment_6f48,
}

impl __move_assignment_2282 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: PageIterator) -> Self {
        Self { base: __assignment_6f48::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_17be {
    pub base: __assignment_3edc,
}

impl __move_assignment_17be {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_e9d8d(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __assignment_3edc::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_065b1(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_3e698(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __assignment_3edc::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_a2133(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut AccountingAllocator) -> Self {
        Self { base: __assignment_3edc::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_a2db {
    pub base: __assignment_2e2c,
}

impl __move_assignment_a2db {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_Assumption_Wildcard) -> Self {
        Self { base: __assignment_2e2c::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_9647 {
    pub base: __variant_detail___assignment___traits_Wildcard_Kind_Kind_ptr_4f597,
}

impl __move_assignment_9647 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: ChangeOp_Kind) -> Self {
        Self { base: __variant_detail___assignment___traits_Wildcard_Kind_Kind_ptr_4f597::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_fd01 {
    pub base: __assignment_6a21,
}

impl __move_assignment_fd01 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: RegisterRepresentation) -> Self {
        Self { base: __assignment_6a21::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_68bd {
    pub base: __variant_detail___assignment___traits_Wildcard_Kind_Kind_ptr_a787c,
}

impl __move_assignment_68bd {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: detail_OptionMatch_Kind_Wildcard_b3c1e) -> Self {
        Self {
            base: __variant_detail___assignment___traits_Wildcard_Kind_Kind_ptr_a787c::new_in_place_index_t_0(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordBinopOp_Kind) -> Self {
        Self {
            base: __variant_detail___assignment___traits_Wildcard_Kind_Kind_ptr_a787c::new_in_place_index_t_2(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: WordBinopOp_Kind) -> Self {
        Self { base: __variant_detail___assignment___traits_Wildcard_Kind_Kind_ptr_a787c::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_0129 {
    pub base: __assignment_31db,
}

impl __move_assignment_0129 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_WordRepresentation_Wildcard) -> Self {
        Self { base: __assignment_31db::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordRepresentation) -> Self {
        Self { base: __assignment_31db::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: WordRepresentation) -> Self {
        Self { base: __assignment_31db::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_1d2f {
    pub base: __assignment_23a8,
}

impl __move_assignment_1d2f {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Float32) -> Self {
        Self { base: __assignment_23a8::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_d8db {
    pub base: __assignment_4bea,
}

impl __move_assignment_d8db {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word) -> Self { Self { base: __assignment_4bea::new(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_ff99 {
    pub base: __assignment_733d,
}

impl __move_assignment_ff99 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: u32) -> Self { Self { base: __assignment_733d::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut V_Word32) -> Self {
        Self { base: __assignment_733d::new_in_place_index_t_2(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_6f27 {
    pub base: __assignment_2aee,
}

impl __move_assignment_6f27 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word64) -> Self {
        Self { base: __assignment_2aee::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_d3d8 {
    pub base: __assignment_5d3f,
}

impl __move_assignment_d3d8 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __assignment_5d3f::new(p1) } }

    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t_0, p2: *mut WasmValue) -> Self {
        Self { base: __assignment_5d3f::new_WasmValue_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: MessageTemplate) -> Self {
        Self { base: __assignment_5d3f::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_8ef6 {
    pub base: __assignment_0413,
}

impl __move_assignment_8ef6 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i32) -> Self { Self { base: __assignment_0413::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: pair_Register_ValueKind) -> Self {
        Self { base: __assignment_0413::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_b17d {
    pub base: __assignment_2475,
}

impl __move_assignment_b17d {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_2475::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0, p2: *mut Ok__string) {
        __assignment_2475::ctor(this as *mut __assignment_2475, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_2475::dtor(this as *mut __assignment_2475); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_5199 {
    pub base: __assignment_8b40,
}

impl __move_assignment_5199 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Duration) -> Self {
        Self { base: __assignment_8b40::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_8b40::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_8b40::dtor(this as *mut __assignment_8b40); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_24e5 {
    pub base: __assignment_0b5b,
}

impl __move_assignment_24e5 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Instant) -> Self {
        Self { base: __assignment_0b5b::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_0b5b::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_0b5b::dtor(this as *mut __assignment_0b5b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_9f72 {
    pub base: __assignment_2563,
}

impl __move_assignment_9f72 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDate) -> Self {
        Self { base: __assignment_2563::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_2563::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_2563::dtor(this as *mut __assignment_2563); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_f9de {
    pub base: __assignment_4e80,
}

impl __move_assignment_f9de {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDateTime) -> Self {
        Self { base: __assignment_4e80::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_4e80::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_4e80::dtor(this as *mut __assignment_4e80); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_fd0d {
    pub base: __assignment_e391,
}

impl __move_assignment_fd0d {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        Self { base: __assignment_e391::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_e391::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_e391::dtor(this as *mut __assignment_e391); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_8e09 {
    pub base: __assignment_b3ba,
}

impl __move_assignment_8e09 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDate) -> Self {
        Self { base: __assignment_b3ba::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_b3ba::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_b3ba::dtor(this as *mut __assignment_b3ba); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_0bf0 {
    pub base: __assignment_fa22,
}

impl __move_assignment_0bf0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDateTime) -> Self {
        Self { base: __assignment_fa22::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_fa22::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_fa22::dtor(this as *mut __assignment_fa22); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_0bbf {
    pub base: __assignment_b754,
}

impl __move_assignment_0bbf {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainMonthDay) -> Self {
        Self { base: __assignment_b754::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_b754::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_b754::dtor(this as *mut __assignment_b754); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_2034 {
    pub base: __assignment_9978,
}

impl __move_assignment_2034 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainTime) -> Self {
        Self { base: __assignment_9978::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_9978::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_9978::dtor(this as *mut __assignment_9978); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_4329 {
    pub base: __assignment_f951,
}

impl __move_assignment_4329 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainYearMonth) -> Self {
        Self { base: __assignment_f951::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_f951::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_f951::dtor(this as *mut __assignment_f951); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_6c1a {
    pub base: __assignment_09fe,
}

impl __move_assignment_6c1a {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Provider) -> Self {
        Self { base: __assignment_09fe::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Err__monostate) -> Self {
        Self { base: __assignment_09fe::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_09fe::dtor(this as *mut __assignment_09fe); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_8b69 {
    pub base: __assignment_e315,
}

impl __move_assignment_8b69 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ZonedDateTime) -> Self {
        Self { base: __assignment_e315::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_e315::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_e315::dtor(this as *mut __assignment_e315); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __move_assignment_1f72 {
    pub base: __assignment_b8be,
}

impl __move_assignment_1f72 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__OwnedRelativeTo) -> Self {
        Self { base: __assignment_b8be::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __assignment_b8be::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __assignment_b8be::dtor(this as *mut __assignment_b8be); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_7c38 {
    pub base: __move_assignment_ece0,
}

impl __copy_assignment_7c38 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __move_assignment_ece0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: BinaryOperationHint) -> Self {
        Self { base: __move_assignment_ece0::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: CompareOperationHint) -> Self {
        Self { base: __move_assignment_ece0::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_90f6 {
    pub base: __move_assignment_2c7a,
}

impl __copy_assignment_90f6 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__bool) -> Self {
        Self { base: __move_assignment_2c7a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_2c7a::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_dc55 {
    pub base: __move_assignment_fc3c,
}

impl __copy_assignment_dc55 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__f64) -> Self {
        Self { base: __move_assignment_fc3c::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_fc3c::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_714a {
    pub base: __move_assignment_1b45,
}

impl __copy_assignment_714a {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__isize) -> Self {
        Self { base: __move_assignment_1b45::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_1b45::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_28cb {
    pub base: __move_assignment_d51a,
}

impl __copy_assignment_28cb {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__i8) -> Self { Self { base: __move_assignment_d51a::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_d51a::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_f131 {
    pub base: __move_assignment_a15c,
}

impl __copy_assignment_f131 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut Ok__TimeZone) -> Self {
        Self { base: __move_assignment_a15c::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_a15c::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_5e2e {
    pub base: __move_assignment_ec5b,
}

impl __copy_assignment_5e2e {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: Local_WasmModuleObject) -> Self {
        Self { base: __move_assignment_ec5b::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Local_Value) -> Self {
        Self { base: __move_assignment_ec5b::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_c591 {
    pub base: __move_assignment_586b,
}

impl __copy_assignment_c591 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut DelayedCounterUpdates_HistogramUpdate) -> Self {
        Self { base: __move_assignment_586b::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(
        p1: in_place_index_t_2,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __move_assignment_586b::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(
        p1: in_place_index_t_1,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __move_assignment_586b::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_2335 {
    pub base: __move_assignment_2282,
}

impl __copy_assignment_2335 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: PageIterator) -> Self {
        Self { base: __move_assignment_2282::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_92a3 {
    pub base: __move_assignment_17be,
}

impl __copy_assignment_92a3 {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_6e1da(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __move_assignment_17be::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_e9d8d(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_35c9a(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __move_assignment_17be::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_3e698(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut AccountingAllocator) -> Self {
        Self { base: __move_assignment_17be::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_ea3f {
    pub base: __move_assignment_a2db,
}

impl __copy_assignment_ea3f {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_Assumption_Wildcard) -> Self {
        Self { base: __move_assignment_a2db::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_6806 {
    pub base: __move_assignment_9647,
}

impl __copy_assignment_6806 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: ChangeOp_Kind) -> Self {
        Self { base: __move_assignment_9647::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_33a4 {
    pub base: __move_assignment_fd01,
}

impl __copy_assignment_33a4 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: RegisterRepresentation) -> Self {
        Self { base: __move_assignment_fd01::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_76e4 {
    pub base: __move_assignment_68bd,
}

impl __copy_assignment_76e4 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: detail_OptionMatch_Kind_Wildcard_b3c1e) -> Self {
        Self { base: __move_assignment_68bd::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordBinopOp_Kind) -> Self {
        Self { base: __move_assignment_68bd::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: WordBinopOp_Kind) -> Self {
        Self { base: __move_assignment_68bd::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_a933 {
    pub base: __move_assignment_0129,
}

impl __copy_assignment_a933 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_WordRepresentation_Wildcard) -> Self {
        Self { base: __move_assignment_0129::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordRepresentation) -> Self {
        Self { base: __move_assignment_0129::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: WordRepresentation) -> Self {
        Self { base: __move_assignment_0129::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_7294 {
    pub base: __move_assignment_1d2f,
}

impl __copy_assignment_7294 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Float32) -> Self {
        Self { base: __move_assignment_1d2f::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_6f11 {
    pub base: __move_assignment_d8db,
}

impl __copy_assignment_6f11 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word) -> Self {
        Self { base: __move_assignment_d8db::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_db83 {
    pub base: __move_assignment_ff99,
}

impl __copy_assignment_db83 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: u32) -> Self { Self { base: __move_assignment_ff99::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut V_Word32) -> Self {
        Self { base: __move_assignment_ff99::new_in_place_index_t_2(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_a8d8 {
    pub base: __move_assignment_6f27,
}

impl __copy_assignment_a8d8 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word64) -> Self {
        Self { base: __move_assignment_6f27::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_4d55 {
    pub base: __move_assignment_d3d8,
}

impl __copy_assignment_4d55 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __move_assignment_d3d8::new(p1) } }

    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t_0, p2: *mut WasmValue) -> Self {
        Self { base: __move_assignment_d3d8::new_WasmValue_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: MessageTemplate) -> Self {
        Self { base: __move_assignment_d3d8::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_c51d {
    pub base: __move_assignment_8ef6,
}

impl __copy_assignment_c51d {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i32) -> Self { Self { base: __move_assignment_8ef6::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: pair_Register_ValueKind) -> Self {
        Self { base: __move_assignment_8ef6::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_1d63 {
    pub base: __move_assignment_b17d,
}

impl __copy_assignment_1d63 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_b17d::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0, p2: *mut Ok__string) {
        __move_assignment_b17d::ctor(this as *mut __move_assignment_b17d, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_b17d::dtor(this as *mut __move_assignment_b17d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_0018 {
    pub base: __move_assignment_5199,
}

impl __copy_assignment_0018 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Duration) -> Self {
        Self { base: __move_assignment_5199::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_5199::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_5199::dtor(this as *mut __move_assignment_5199); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_9af0 {
    pub base: __move_assignment_24e5,
}

impl __copy_assignment_9af0 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Instant) -> Self {
        Self { base: __move_assignment_24e5::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_24e5::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_24e5::dtor(this as *mut __move_assignment_24e5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_a0d2 {
    pub base: __move_assignment_9f72,
}

impl __copy_assignment_a0d2 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDate) -> Self {
        Self { base: __move_assignment_9f72::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_9f72::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_9f72::dtor(this as *mut __move_assignment_9f72); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_21b7 {
    pub base: __move_assignment_f9de,
}

impl __copy_assignment_21b7 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDateTime) -> Self {
        Self { base: __move_assignment_f9de::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_f9de::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_f9de::dtor(this as *mut __move_assignment_f9de); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_0742 {
    pub base: __move_assignment_fd0d,
}

impl __copy_assignment_0742 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        Self { base: __move_assignment_fd0d::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_fd0d::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_fd0d::dtor(this as *mut __move_assignment_fd0d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_cbbc {
    pub base: __move_assignment_8e09,
}

impl __copy_assignment_cbbc {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDate) -> Self {
        Self { base: __move_assignment_8e09::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_8e09::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_8e09::dtor(this as *mut __move_assignment_8e09); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_1afd {
    pub base: __move_assignment_0bf0,
}

impl __copy_assignment_1afd {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDateTime) -> Self {
        Self { base: __move_assignment_0bf0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_0bf0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_0bf0::dtor(this as *mut __move_assignment_0bf0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_5b27 {
    pub base: __move_assignment_0bbf,
}

impl __copy_assignment_5b27 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainMonthDay) -> Self {
        Self { base: __move_assignment_0bbf::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_0bbf::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_0bbf::dtor(this as *mut __move_assignment_0bbf); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_4d40 {
    pub base: __move_assignment_2034,
}

impl __copy_assignment_4d40 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainTime) -> Self {
        Self { base: __move_assignment_2034::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_2034::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_2034::dtor(this as *mut __move_assignment_2034); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_7757 {
    pub base: __move_assignment_4329,
}

impl __copy_assignment_7757 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainYearMonth) -> Self {
        Self { base: __move_assignment_4329::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_4329::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_4329::dtor(this as *mut __move_assignment_4329); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_fd5a {
    pub base: __move_assignment_6c1a,
}

impl __copy_assignment_fd5a {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Provider) -> Self {
        Self { base: __move_assignment_6c1a::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Err__monostate) -> Self {
        Self { base: __move_assignment_6c1a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_6c1a::dtor(this as *mut __move_assignment_6c1a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_8637 {
    pub base: __move_assignment_8b69,
}

impl __copy_assignment_8637 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ZonedDateTime) -> Self {
        Self { base: __move_assignment_8b69::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_8b69::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_8b69::dtor(this as *mut __move_assignment_8b69); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __copy_assignment_d24d {
    pub base: __move_assignment_1f72,
}

impl __copy_assignment_d24d {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__OwnedRelativeTo) -> Self {
        Self { base: __move_assignment_1f72::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __move_assignment_1f72::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __move_assignment_1f72::dtor(this as *mut __move_assignment_1f72); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_i32_pair_Register_ValueKind {
    pub base: __copy_assignment_c51d,
}

impl __impl_i32_pair_Register_ValueKind {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: i32) -> Self { Self { base: __copy_assignment_c51d::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: pair_Register_ValueKind) -> Self {
        Self { base: __copy_assignment_c51d::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_monostate_cf6f {
    pub base: __copy_assignment_7c38,
}

impl __impl_monostate_cf6f {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: monostate) -> Self {
        Self { base: __copy_assignment_7c38::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: BinaryOperationHint) -> Self {
        Self { base: __copy_assignment_7c38::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: CompareOperationHint) -> Self {
        Self { base: __copy_assignment_7c38::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Ok__bool_Err__TemporalError {
    pub base: __copy_assignment_90f6,
}

impl __impl_Ok__bool_Err__TemporalError {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__bool) -> Self {
        Self { base: __copy_assignment_90f6::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_90f6::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Ok__f64_Err__TemporalError {
    pub base: __copy_assignment_dc55,
}

impl __impl_Ok__f64_Err__TemporalError {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__f64) -> Self {
        Self { base: __copy_assignment_dc55::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_dc55::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Ok__isize_Err__TemporalError {
    pub base: __copy_assignment_714a,
}

impl __impl_Ok__isize_Err__TemporalError {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__isize) -> Self {
        Self { base: __copy_assignment_714a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_714a::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Ok__i8_Err__TemporalError {
    pub base: __copy_assignment_28cb,
}

impl __impl_Ok__i8_Err__TemporalError {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: Ok__i8) -> Self { Self { base: __copy_assignment_28cb::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_28cb::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Ok__string_Err__TemporalError {
    pub base: __copy_assignment_1d63,
}

impl __impl_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_1d63::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_index_t_0, p2: *mut Ok__string) {
        __copy_assignment_1d63::ctor(this as *mut __copy_assignment_1d63, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_1d63::dtor(this as *mut __copy_assignment_1d63); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_fcff {
    pub base: __copy_assignment_0018,
}

impl __impl_fcff {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Duration) -> Self {
        Self { base: __copy_assignment_0018::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_0018::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_0018::dtor(this as *mut __copy_assignment_0018); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_9daf {
    pub base: __copy_assignment_9af0,
}

impl __impl_9daf {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Instant) -> Self {
        Self { base: __copy_assignment_9af0::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_9af0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_9af0::dtor(this as *mut __copy_assignment_9af0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_ac59 {
    pub base: __copy_assignment_a0d2,
}

impl __impl_ac59 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDate) -> Self {
        Self { base: __copy_assignment_a0d2::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_a0d2::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_a0d2::dtor(this as *mut __copy_assignment_a0d2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_1abf {
    pub base: __copy_assignment_21b7,
}

impl __impl_1abf {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedDateTime) -> Self {
        Self { base: __copy_assignment_21b7::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_21b7::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_21b7::dtor(this as *mut __copy_assignment_21b7); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_e2bd {
    pub base: __copy_assignment_0742,
}

impl __impl_e2bd {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        Self { base: __copy_assignment_0742::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_0742::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_0742::dtor(this as *mut __copy_assignment_0742); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_8e11 {
    pub base: __copy_assignment_cbbc,
}

impl __impl_8e11 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDate) -> Self {
        Self { base: __copy_assignment_cbbc::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_cbbc::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_cbbc::dtor(this as *mut __copy_assignment_cbbc); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_2cec {
    pub base: __copy_assignment_1afd,
}

impl __impl_2cec {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainDateTime) -> Self {
        Self { base: __copy_assignment_1afd::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_1afd::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_1afd::dtor(this as *mut __copy_assignment_1afd); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_af1d {
    pub base: __copy_assignment_5b27,
}

impl __impl_af1d {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainMonthDay) -> Self {
        Self { base: __copy_assignment_5b27::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_5b27::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_5b27::dtor(this as *mut __copy_assignment_5b27); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_b2b2 {
    pub base: __copy_assignment_4d40,
}

impl __impl_b2b2 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainTime) -> Self {
        Self { base: __copy_assignment_4d40::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_4d40::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_4d40::dtor(this as *mut __copy_assignment_4d40); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_7c45 {
    pub base: __copy_assignment_7757,
}

impl __impl_7c45 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_PlainYearMonth) -> Self {
        Self { base: __copy_assignment_7757::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_7757::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_7757::dtor(this as *mut __copy_assignment_7757); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_8990 {
    pub base: __copy_assignment_fd5a,
}

impl __impl_8990 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_Provider) -> Self {
        Self { base: __copy_assignment_fd5a::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Err__monostate) -> Self {
        Self { base: __copy_assignment_fd5a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_fd5a::dtor(this as *mut __copy_assignment_fd5a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_dcf4 {
    pub base: __copy_assignment_8637,
}

impl __impl_dcf4 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__unique_ptr_ZonedDateTime) -> Self {
        Self { base: __copy_assignment_8637::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_8637::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_8637::dtor(this as *mut __copy_assignment_8637); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_cff7 {
    pub base: __copy_assignment_d24d,
}

impl __impl_cff7 {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: *mut Ok__OwnedRelativeTo) -> Self {
        Self { base: __copy_assignment_d24d::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_d24d::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __copy_assignment_d24d::dtor(this as *mut __copy_assignment_d24d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Ok__TimeZone_Err__TemporalError {
    pub base: __copy_assignment_f131,
}

impl __impl_Ok__TimeZone_Err__TemporalError {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut Ok__TimeZone) -> Self {
        Self { base: __copy_assignment_f131::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut Err__TemporalError) -> Self {
        Self { base: __copy_assignment_f131::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_61cb {
    pub base: __copy_assignment_5e2e,
}

impl __impl_61cb {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: Local_WasmModuleObject) -> Self {
        Self { base: __copy_assignment_5e2e::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: Local_Value) -> Self {
        Self { base: __copy_assignment_5e2e::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_HistogramUpdate_ad7a {
    pub base: __copy_assignment_c591,
}

impl __impl_HistogramUpdate_ad7a {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: *mut DelayedCounterUpdates_HistogramUpdate) -> Self {
        Self { base: __copy_assignment_c591::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(
        p1: in_place_index_t_2,
        p2: *mut DelayedCounterUpdates_StatsCounterUpdate,
    ) -> Self {
        Self { base: __copy_assignment_c591::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(
        p1: in_place_index_t_1,
        p2: *mut DelayedCounterUpdates_TimedHistogramUpdate,
    ) -> Self {
        Self { base: __copy_assignment_c591::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_PageIterator_LargePageIterator {
    pub base: __copy_assignment_2335,
}

impl __impl_PageIterator_LargePageIterator {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: PageIterator) -> Self {
        Self { base: __copy_assignment_2335::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Zone_ptr_AccountingAllocator_ptr {
    pub base: __copy_assignment_92a3,
}

impl __impl_Zone_ptr_AccountingAllocator_ptr {
    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_b9e77(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __copy_assignment_92a3::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_6e1da(p1, p2) }
    }

    #[inline]
    pub unsafe fn __variant_detail_new_in_place_index_t_0_Zone_ptr_ref_1424a(
        p1: in_place_index_t_0,
        p2: *mut Zone,
    ) -> Self {
        Self { base: __copy_assignment_92a3::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_35c9a(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: *mut AccountingAllocator) -> Self {
        Self { base: __copy_assignment_92a3::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Wildcard_37e2 {
    pub base: __copy_assignment_ea3f,
}

impl __impl_Wildcard_37e2 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_Assumption_Wildcard) -> Self {
        Self { base: __copy_assignment_ea3f::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___impl_Wildcard_Kind_Kind_ptr_60c28 {
    pub base: __copy_assignment_6806,
}

impl __variant_detail___impl_Wildcard_Kind_Kind_ptr_60c28 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: ChangeOp_Kind) -> Self {
        Self { base: __copy_assignment_6806::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Wildcard_9f39 {
    pub base: __copy_assignment_33a4,
}

impl __impl_Wildcard_9f39 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: RegisterRepresentation) -> Self {
        Self { base: __copy_assignment_33a4::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __variant_detail___impl_Wildcard_Kind_Kind_ptr_4802a {
    pub base: __copy_assignment_76e4,
}

impl __variant_detail___impl_Wildcard_Kind_Kind_ptr_4802a {
    #[inline]
    pub unsafe fn new_in_place_index_t_0(p1: in_place_index_t_0, p2: detail_OptionMatch_Kind_Wildcard_b3c1e) -> Self {
        Self { base: __copy_assignment_76e4::new_in_place_index_t_0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordBinopOp_Kind) -> Self {
        Self { base: __copy_assignment_76e4::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new(p1: in_place_index_t_1, p2: WordBinopOp_Kind) -> Self {
        Self { base: __copy_assignment_76e4::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Wildcard_4340 {
    pub base: __copy_assignment_a933,
}

impl __impl_Wildcard_4340 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0, p2: OptionMatch_WordRepresentation_Wildcard) -> Self {
        Self { base: __copy_assignment_a933::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut WordRepresentation) -> Self {
        Self { base: __copy_assignment_a933::new_in_place_index_t_2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: WordRepresentation) -> Self {
        Self { base: __copy_assignment_a933::new_in_place_index_t_1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Wildcard_OpIndex_OpIndex_ptr_f32 {
    pub base: __copy_assignment_7294,
}

impl __impl_Wildcard_OpIndex_OpIndex_ptr_f32 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Float32) -> Self {
        Self { base: __copy_assignment_7294::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Wildcard_OpIndex_OpIndex_ptr {
    pub base: __copy_assignment_6f11,
}

impl __impl_Wildcard_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word) -> Self {
        Self { base: __copy_assignment_6f11::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Wildcard_OpIndex_OpIndex_ptr_u32 {
    pub base: __copy_assignment_db83,
}

impl __impl_Wildcard_OpIndex_OpIndex_ptr_u32 {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_3, p2: u32) -> Self { Self { base: __copy_assignment_db83::new(p1, p2) } }

    #[inline]
    pub unsafe fn new_in_place_index_t_2(p1: in_place_index_t_2, p2: *mut V_Word32) -> Self {
        Self { base: __copy_assignment_db83::new_in_place_index_t_2(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_Wildcard_OpIndex_508f {
    pub base: __copy_assignment_a8d8,
}

impl __impl_Wildcard_OpIndex_508f {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_2, p2: *mut V_Word64) -> Self {
        Self { base: __copy_assignment_a8d8::new(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __impl_WasmValue_MessageTemplate {
    pub base: __copy_assignment_4d55,
}

impl __impl_WasmValue_MessageTemplate {
    #[inline]
    pub unsafe fn new(p1: in_place_index_t_0) -> Self { Self { base: __copy_assignment_4d55::new(p1) } }

    #[inline]
    pub unsafe fn new_WasmValue_ref(p1: in_place_index_t_0, p2: *mut WasmValue) -> Self {
        Self { base: __copy_assignment_4d55::new_WasmValue_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_index_t_1(p1: in_place_index_t_1, p2: MessageTemplate) -> Self {
        Self { base: __copy_assignment_4d55::new_in_place_index_t_1(p1, p2) }
    }
}

impl __impl_PageIterator_LargePageIterator {
    #[inline]
    pub unsafe fn __assign_0_PageIterator(this: *mut Self, __arg: *mut PageIterator) {
        __assignment_6f48::__assign_alt_0_PageIterator_PageIterator(
            &raw mut (*this).base.base.base,
            __access___base::__get_alt_0_2ef5(this),
            __arg,
        );
    }

    #[inline]
    pub unsafe fn __assign_1_LargePageIterator(this: *mut Self, __arg: *mut LargePageIterator) {
        __assignment_6f48::__assign_alt_1_597c(
            &raw mut (*this).base.base.base,
            __access___base::__get_alt_1_aa90(this),
            __arg,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_i32_pair_Register_ValueKind {
    pub __impl_: __impl_i32_pair_Register_ValueKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_monostate_1e5d {
    pub __impl_: __impl_monostate_cf6f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Ok__bool_Err__TemporalError {
    pub __impl_: __impl_Ok__bool_Err__TemporalError,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Ok__f64_Err__TemporalError {
    pub __impl_: __impl_Ok__f64_Err__TemporalError,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Ok__isize_Err__TemporalError {
    pub __impl_: __impl_Ok__isize_Err__TemporalError,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Ok__i8_Err__TemporalError {
    pub __impl_: __impl_Ok__i8_Err__TemporalError,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Ok__string_Err__TemporalError {
    pub __impl_: __impl_Ok__string_Err__TemporalError,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_7873 {
    pub __impl_: __impl_fcff,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_ba0a {
    pub __impl_: __impl_9daf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_4cc7 {
    pub __impl_: __impl_ac59,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_50c2 {
    pub __impl_: __impl_1abf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_94bb {
    pub __impl_: __impl_e2bd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_0b56 {
    pub __impl_: __impl_8e11,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_f66e {
    pub __impl_: __impl_2cec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_217a {
    pub __impl_: __impl_af1d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_c8e2 {
    pub __impl_: __impl_b2b2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_3d19 {
    pub __impl_: __impl_7c45,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_41cd {
    pub __impl_: __impl_8990,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_315b {
    pub __impl_: __impl_dcf4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_0772 {
    pub __impl_: __impl_cff7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Ok__TimeZone_Err__TemporalError {
    pub __impl_: __impl_Ok__TimeZone_Err__TemporalError,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_5f3a {
    pub __impl_: __impl_61cb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_HistogramUpdate_4b84 {
    pub __impl_: __impl_HistogramUpdate_ad7a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_PageIterator_LargePageIterator {
    pub __impl_: __impl_PageIterator_LargePageIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Zone_ptr_AccountingAllocator_ptr {
    pub __impl_: __impl_Zone_ptr_AccountingAllocator_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Wildcard_4ba4 {
    pub __impl_: __impl_Wildcard_37e2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd {
    pub __impl_: __variant_detail___impl_Wildcard_Kind_Kind_ptr_60c28,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Wildcard_2477 {
    pub __impl_: __impl_Wildcard_9f39,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_variant_Wildcard_Kind_Kind_ptr_86831 {
    pub __impl_: __variant_detail___impl_Wildcard_Kind_Kind_ptr_4802a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Wildcard_de64 {
    pub __impl_: __impl_Wildcard_4340,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Wildcard_OpIndex_OpIndex_ptr_f32 {
    pub __impl_: __impl_Wildcard_OpIndex_OpIndex_ptr_f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Wildcard_OpIndex_OpIndex_ptr {
    pub __impl_: __impl_Wildcard_OpIndex_OpIndex_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Wildcard_OpIndex_OpIndex_ptr_u32 {
    pub __impl_: __impl_Wildcard_OpIndex_OpIndex_ptr_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_Wildcard_OpIndex_cb55 {
    pub __impl_: __impl_Wildcard_OpIndex_508f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct variant_WasmValue_MessageTemplate {
    pub __impl_: __impl_WasmValue_MessageTemplate,
}

impl variant_WasmValue_MessageTemplate {
    #[inline]
    pub unsafe fn new_WasmValue_0() -> Self {
        Self { __impl_: __impl_WasmValue_MessageTemplate::new(in_place_index_0) }
    }
}

impl variant_i32_pair_Register_ValueKind {
    #[inline]
    pub unsafe fn new_i32_0_0_0_i32_0_0(__arg: i32) -> Self {
        Self { __impl_: __impl_i32_pair_Register_ValueKind::new(in_place_index_0, __arg) }
    }

    #[inline]
    pub unsafe fn new_590c(__arg: pair_Register_ValueKind) -> Self {
        Self { __impl_: __impl_i32_pair_Register_ValueKind::new_in_place_index_t_1(in_place_index_1, __arg) }
    }
}

impl variant_monostate_1e5d {
    #[inline]
    pub unsafe fn new_a06b(__arg: BinaryOperationHint) -> Self {
        Self { __impl_: __impl_monostate_cf6f::new_in_place_index_t_2(in_place_index_2, __arg) }
    }

    #[inline]
    pub unsafe fn new_a86d(__arg: CompareOperationHint) -> Self {
        Self { __impl_: __impl_monostate_cf6f::new_in_place_index_t_1(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_monostate_0_0_0_monostate_0_0(__arg: monostate) -> Self {
        Self { __impl_: __impl_monostate_cf6f::new(in_place_index_0, __arg) }
    }
}

impl variant_Ok__bool_Err__TemporalError {
    #[inline]
    pub unsafe fn new_2c1a(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_Ok__bool_Err__TemporalError::new_in_place_index_t_1(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_Ok__bool_0_0_0_Ok__bool_0_0(__arg: Ok__bool) -> Self {
        Self { __impl_: __impl_Ok__bool_Err__TemporalError::new(in_place_index_0, __arg) }
    }
}

impl variant_Ok__f64_Err__TemporalError {
    #[inline]
    pub unsafe fn new_8d2e(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_Ok__f64_Err__TemporalError::new_in_place_index_t_1(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_Ok__f64_0_0_0_Ok__f64_0_0(__arg: Ok__f64) -> Self {
        Self { __impl_: __impl_Ok__f64_Err__TemporalError::new(in_place_index_0, __arg) }
    }
}

impl variant_Ok__isize_Err__TemporalError {
    #[inline]
    pub unsafe fn new_0ce3(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_Ok__isize_Err__TemporalError::new_in_place_index_t_1(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_Ok__isize_0_0_0_Ok__isize_0_0(__arg: Ok__isize) -> Self {
        Self { __impl_: __impl_Ok__isize_Err__TemporalError::new(in_place_index_0, __arg) }
    }
}

impl variant_Ok__i8_Err__TemporalError {
    #[inline]
    pub unsafe fn new_0bbb(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_Ok__i8_Err__TemporalError::new_in_place_index_t_1(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_Ok__i8_0_0_0_Ok__i8_0_0(__arg: Ok__i8) -> Self {
        Self { __impl_: __impl_Ok__i8_Err__TemporalError::new(in_place_index_0, __arg) }
    }
}

impl variant_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn new_6662(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_Ok__string_Err__TemporalError::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn ctor_Ok__string_0_0_0_Ok__string_0_0(this: *mut Self, __arg: *mut Ok__string) {
        __impl_Ok__string_Err__TemporalError::ctor(&raw mut (*this).__impl_, in_place_index_0, __arg);
    }
}

impl variant_7873 {
    #[inline]
    pub unsafe fn new_eabc(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_fcff::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_585a(__arg: *mut Ok__unique_ptr_Duration) -> Self {
        Self { __impl_: __impl_fcff::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_ba0a {
    #[inline]
    pub unsafe fn new_0f24(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_9daf::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_c753(__arg: *mut Ok__unique_ptr_Instant) -> Self {
        Self { __impl_: __impl_9daf::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_4cc7 {
    #[inline]
    pub unsafe fn new_7a48(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_ac59::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_b7d5(__arg: *mut Ok__unique_ptr_ParsedDate) -> Self {
        Self { __impl_: __impl_ac59::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_50c2 {
    #[inline]
    pub unsafe fn new_8031(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_1abf::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_4810(__arg: *mut Ok__unique_ptr_ParsedDateTime) -> Self {
        Self { __impl_: __impl_1abf::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_94bb {
    #[inline]
    pub unsafe fn new_4b41(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_e2bd::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_5a91(__arg: *mut Ok__unique_ptr_ParsedZonedDateTime) -> Self {
        Self { __impl_: __impl_e2bd::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_0b56 {
    #[inline]
    pub unsafe fn new_08dc(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_8e11::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_968f(__arg: *mut Ok__unique_ptr_PlainDate) -> Self {
        Self { __impl_: __impl_8e11::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_f66e {
    #[inline]
    pub unsafe fn new_cb34(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_2cec::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_e282(__arg: *mut Ok__unique_ptr_PlainDateTime) -> Self {
        Self { __impl_: __impl_2cec::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_217a {
    #[inline]
    pub unsafe fn new_ba97(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_af1d::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_a305(__arg: *mut Ok__unique_ptr_PlainMonthDay) -> Self {
        Self { __impl_: __impl_af1d::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_c8e2 {
    #[inline]
    pub unsafe fn new_a90a(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_b2b2::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_347b(__arg: *mut Ok__unique_ptr_PlainTime) -> Self {
        Self { __impl_: __impl_b2b2::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_3d19 {
    #[inline]
    pub unsafe fn new_b41d(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_7c45::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_8073(__arg: *mut Ok__unique_ptr_PlainYearMonth) -> Self {
        Self { __impl_: __impl_7c45::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_41cd {
    #[inline]
    pub unsafe fn new_Err__monostate_0_0dd8(__arg: Err__monostate) -> Self {
        Self { __impl_: __impl_8990::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_2875(__arg: *mut Ok__unique_ptr_Provider) -> Self {
        Self { __impl_: __impl_8990::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_315b {
    #[inline]
    pub unsafe fn new_4cf8(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_dcf4::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_b27a(__arg: *mut Ok__unique_ptr_ZonedDateTime) -> Self {
        Self { __impl_: __impl_dcf4::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_0772 {
    #[inline]
    pub unsafe fn new_ff10(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_cff7::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_a7e7(__arg: *mut Ok__OwnedRelativeTo) -> Self {
        Self { __impl_: __impl_cff7::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_Ok__TimeZone_Err__TemporalError {
    #[inline]
    pub unsafe fn new_7e41(__arg: *mut Err__TemporalError) -> Self {
        Self { __impl_: __impl_Ok__TimeZone_Err__TemporalError::new_in_place_index_t_1(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_Ok__TimeZone_0_0_22d9(__arg: *mut Ok__TimeZone) -> Self {
        Self { __impl_: __impl_Ok__TimeZone_Err__TemporalError::new(in_place_index_0, __arg) }
    }
}

impl variant_5f3a {
    #[inline]
    pub unsafe fn new_Local_Value_0_0_8957(__arg: Local_Value) -> Self {
        Self { __impl_: __impl_61cb::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_0af2(__arg: Local_WasmModuleObject) -> Self {
        Self { __impl_: __impl_61cb::new_in_place_index_t_0(in_place_index_0, __arg) }
    }
}

impl variant_HistogramUpdate_4b84 {
    #[inline]
    pub unsafe fn new_HistogramUpdate_7bac(__arg: *mut DelayedCounterUpdates_HistogramUpdate) -> Self {
        Self { __impl_: __impl_HistogramUpdate_ad7a::new(in_place_index_0, __arg) }
    }

    #[inline]
    pub unsafe fn new_ae41(__arg: *mut DelayedCounterUpdates_StatsCounterUpdate) -> Self {
        Self { __impl_: __impl_HistogramUpdate_ad7a::new_in_place_index_t_2(in_place_index_2, __arg) }
    }

    #[inline]
    pub unsafe fn new_8fd1(__arg: *mut DelayedCounterUpdates_TimedHistogramUpdate) -> Self {
        Self { __impl_: __impl_HistogramUpdate_ad7a::new_in_place_index_t_1(in_place_index_1, __arg) }
    }
}

impl variant_PageIterator_LargePageIterator {
    #[inline]
    pub unsafe fn new_PageIterator_0_0_1830(__arg: PageIterator) -> Self {
        Self { __impl_: __impl_PageIterator_LargePageIterator::new(in_place_index_0, __arg) }
    }
}

impl variant_Zone_ptr_AccountingAllocator_ptr {
    #[inline]
    pub unsafe fn new_2c4c(__arg: *mut AccountingAllocator) -> Self {
        Self { __impl_: __impl_Zone_ptr_AccountingAllocator_ptr::new_in_place_index_t_1(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_Zone_ptr_ref_0_0_0_Zone_ptr_0_0(__arg: *mut Zone) -> Self {
        Self {
            __impl_:
                __impl_Zone_ptr_AccountingAllocator_ptr::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_b9e77(
                    in_place_index_0,
                    __arg,
                ),
        }
    }

    #[inline]
    pub unsafe fn new_Zone_ptr_0_0_0_Zone_ptr_0_0(__arg: *mut Zone) -> Self {
        Self {
            __impl_:
                __impl_Zone_ptr_AccountingAllocator_ptr::__variant_detail_new_in_place_index_t_0_Zone_ptr_ref_1424a(
                    in_place_index_0,
                    __arg,
                ),
        }
    }
}

impl variant_Wildcard_4ba4 {
    #[inline]
    pub unsafe fn new_Wildcard_0_0_0_Wildcard_0_0(__arg: OptionMatch_Assumption_Wildcard) -> Self {
        Self { __impl_: __impl_Wildcard_37e2::new(in_place_index_0, __arg) }
    }
}

impl __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd {
    #[inline]
    pub unsafe fn new_Kind_ref_0_0_0_Kind_1_0(__arg: ChangeOp_Kind) -> Self {
        Self { __impl_: __variant_detail___impl_Wildcard_Kind_Kind_ptr_60c28::new(in_place_index_1, __arg) }
    }
}

impl variant_Wildcard_2477 {
    #[inline]
    pub unsafe fn new_494f(__arg: RegisterRepresentation) -> Self {
        Self { __impl_: __impl_Wildcard_9f39::new(in_place_index_1, __arg) }
    }
}

impl __Cr_variant_Wildcard_Kind_Kind_ptr_86831 {
    #[inline]
    pub unsafe fn new_Kind_ref_0_0_0_Kind_1_0(__arg: WordBinopOp_Kind) -> Self {
        Self { __impl_: __variant_detail___impl_Wildcard_Kind_Kind_ptr_4802a::new(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_Kind_ptr_ref_0_0_0_Kind_ptr_2_0(__arg: *mut WordBinopOp_Kind) -> Self {
        Self {
            __impl_: __variant_detail___impl_Wildcard_Kind_Kind_ptr_4802a::new_in_place_index_t_2(
                in_place_index_2,
                __arg,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_Wildcard_0_0_0_Wildcard_0_0(__arg: detail_OptionMatch_Kind_Wildcard_b3c1e) -> Self {
        Self {
            __impl_: __variant_detail___impl_Wildcard_Kind_Kind_ptr_4802a::new_in_place_index_t_0(
                in_place_index_0,
                __arg,
            ),
        }
    }
}

impl variant_Wildcard_de64 {
    #[inline]
    pub unsafe fn new_f4a8(__arg: WordRepresentation) -> Self {
        Self { __impl_: __impl_Wildcard_4340::new_in_place_index_t_1(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_206d(__arg: *mut WordRepresentation) -> Self {
        Self { __impl_: __impl_Wildcard_4340::new_in_place_index_t_2(in_place_index_2, __arg) }
    }

    #[inline]
    pub unsafe fn new_Wildcard_0_0_0_Wildcard_0_0(__arg: OptionMatch_WordRepresentation_Wildcard) -> Self {
        Self { __impl_: __impl_Wildcard_4340::new(in_place_index_0, __arg) }
    }
}

impl variant_Wildcard_OpIndex_OpIndex_ptr_f32 {
    #[inline]
    pub unsafe fn new_2ca9(__arg: *mut V_Float32) -> Self {
        Self { __impl_: __impl_Wildcard_OpIndex_OpIndex_ptr_f32::new(in_place_index_2, __arg) }
    }
}

impl variant_Wildcard_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn new_V_Word_ptr_ref_0_a3da(__arg: *mut V_Word) -> Self {
        Self { __impl_: __impl_Wildcard_OpIndex_OpIndex_ptr::new(in_place_index_2, __arg) }
    }
}

impl variant_Wildcard_OpIndex_OpIndex_ptr_u32 {
    #[inline]
    pub unsafe fn new_u32_ref_0_0_0_u32_3_0(__arg: u32) -> Self {
        Self { __impl_: __impl_Wildcard_OpIndex_OpIndex_ptr_u32::new(in_place_index_3, __arg) }
    }

    #[inline]
    pub unsafe fn new_V_Word32_ptr_ref_fdba(__arg: *mut V_Word32) -> Self {
        Self { __impl_: __impl_Wildcard_OpIndex_OpIndex_ptr_u32::new_in_place_index_t_2(in_place_index_2, __arg) }
    }
}

impl variant_Wildcard_OpIndex_cb55 {
    #[inline]
    pub unsafe fn new_V_Word64_ptr_ref_f016(__arg: *mut V_Word64) -> Self {
        Self { __impl_: __impl_Wildcard_OpIndex_508f::new(in_place_index_2, __arg) }
    }
}

impl variant_WasmValue_MessageTemplate {
    #[inline]
    pub unsafe fn new_MessageTemplate_c7e9(__arg: MessageTemplate) -> Self {
        Self { __impl_: __impl_WasmValue_MessageTemplate::new_in_place_index_t_1(in_place_index_1, __arg) }
    }

    #[inline]
    pub unsafe fn new_WasmValue_0_0_0_WasmValue_0_0(__arg: *mut WasmValue) -> Self {
        Self { __impl_: __impl_WasmValue_MessageTemplate::new_WasmValue_ref(in_place_index_0, __arg) }
    }
}

impl variant_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_Ok__string_Err__TemporalError::dtor(&raw mut (*this).__impl_); }
}

impl variant_7873 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_fcff::dtor(&raw mut (*this).__impl_); }
}

impl variant_ba0a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_9daf::dtor(&raw mut (*this).__impl_); }
}

impl variant_4cc7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_ac59::dtor(&raw mut (*this).__impl_); }
}

impl variant_50c2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_1abf::dtor(&raw mut (*this).__impl_); }
}

impl variant_94bb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_e2bd::dtor(&raw mut (*this).__impl_); }
}

impl variant_0b56 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_8e11::dtor(&raw mut (*this).__impl_); }
}

impl variant_f66e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_2cec::dtor(&raw mut (*this).__impl_); }
}

impl variant_217a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_af1d::dtor(&raw mut (*this).__impl_); }
}

impl variant_c8e2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_b2b2::dtor(&raw mut (*this).__impl_); }
}

impl variant_3d19 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_7c45::dtor(&raw mut (*this).__impl_); }
}

impl variant_41cd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_8990::dtor(&raw mut (*this).__impl_); }
}

impl variant_315b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_dcf4::dtor(&raw mut (*this).__impl_); }
}

impl variant_0772 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __impl_cff7::dtor(&raw mut (*this).__impl_); }
}

impl variant_PageIterator_LargePageIterator {
    #[inline]
    pub unsafe fn op_assign_da0e(this: *mut Self, __arg: *mut LargePageIterator) -> *mut Self {
        __impl_PageIterator_LargePageIterator::__assign_1_LargePageIterator(&raw mut (*this).__impl_, __arg);
        this
    }

    #[inline]
    pub unsafe fn op_assign_PageIterator_0_PageIterator_0_0(this: *mut Self, __arg: *mut PageIterator) -> *mut Self {
        __impl_PageIterator_LargePageIterator::__assign_0_PageIterator(&raw mut (*this).__impl_, __arg);
        this
    }
}

impl variant_i32_pair_Register_ValueKind {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_monostate_1e5d {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_Ok__bool_Err__TemporalError {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_Ok__bool_Err__TemporalError::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_Ok__f64_Err__TemporalError {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_Ok__f64_Err__TemporalError::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_Ok__isize_Err__TemporalError {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_Ok__isize_Err__TemporalError::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_Ok__i8_Err__TemporalError {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_Ok__i8_Err__TemporalError::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_Ok__string_Err__TemporalError::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_7873 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_35f7::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_ba0a {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_a0c7::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_4cc7 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_6b92::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_50c2 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_ffd6::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_94bb {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_3fdb::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_0b56 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_09c9::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_f66e {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_c10e::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_217a {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_d2eb::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_c8e2 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_bf79::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_3d19 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_bb6b::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_41cd {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_022d::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_315b {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_556e::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_0772 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_1_5b56::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_Ok__TimeZone_Err__TemporalError {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_Ok__TimeZone_2da2::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_HistogramUpdate_4b84 {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_0e5e::valueless_by_exception(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_PageIterator_LargePageIterator {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_Wildcard_4ba4 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_Wildcard_2477 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl __Cr_variant_Wildcard_Kind_Kind_ptr_86831 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_Wildcard_de64 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_Wildcard_OpIndex_OpIndex_ptr_f32 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_Wildcard_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_Wildcard_OpIndex_OpIndex_ptr_u32 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_Wildcard_OpIndex_cb55 {
    #[inline]
    pub unsafe fn valueless_by_exception(self) -> bool {
        self.__impl_.base.base.base.base.base.base.base.base.valueless_by_exception()
    }
}

impl variant_WasmValue_MessageTemplate {
    #[inline]
    pub unsafe fn valueless_by_exception(this: *const Self) -> bool {
        __base_0_WasmValue_MessageTemplate::valueless_by_exception(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_i32_pair_Register_ValueKind {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_monostate_1e5d {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_Ok__bool_Err__TemporalError {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_Ok__bool_Err__TemporalError::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_Ok__f64_Err__TemporalError {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_Ok__f64_Err__TemporalError::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_Ok__isize_Err__TemporalError {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_Ok__isize_Err__TemporalError::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_Ok__i8_Err__TemporalError {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_Ok__i8_Err__TemporalError::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_Ok__string_Err__TemporalError {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_Ok__string_Err__TemporalError::index(
            &raw const (*this).__impl_.base.base.base.base.base.base.base.base,
        )
    }
}

impl variant_7873 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_35f7::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_ba0a {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_a0c7::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_4cc7 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_6b92::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_50c2 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_ffd6::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_94bb {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_3fdb::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_0b56 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_09c9::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_f66e {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_c10e::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_217a {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_d2eb::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_c8e2 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_bf79::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_3d19 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_bb6b::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_41cd {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_022d::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_315b {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_556e::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_0772 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_1_5b56::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_Ok__TimeZone_Err__TemporalError {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_Ok__TimeZone_2da2::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_HistogramUpdate_4b84 {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_0e5e::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

impl variant_PageIterator_LargePageIterator {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_Wildcard_4ba4 {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_Wildcard_2477 {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl __Cr_variant_Wildcard_Kind_Kind_ptr_86831 {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_Wildcard_de64 {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_Wildcard_OpIndex_OpIndex_ptr_f32 {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_Wildcard_OpIndex_OpIndex_ptr {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_Wildcard_OpIndex_OpIndex_ptr_u32 {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_Wildcard_OpIndex_cb55 {
    #[inline]
    pub unsafe fn index(self) -> usize { self.__impl_.base.base.base.base.base.base.base.base.index() }
}

impl variant_WasmValue_MessageTemplate {
    #[inline]
    pub unsafe fn index(this: *const Self) -> usize {
        __base_0_WasmValue_MessageTemplate::index(&raw const (*this).__impl_.base.base.base.base.base.base.base.base)
    }
}

#[inline]
pub unsafe fn __holds_alternative_0_i32_pair_Register_ValueKind(__v: variant_i32_pair_Register_ValueKind) -> bool {
    __v.index() == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_monostate_e6ad(__v: variant_monostate_1e5d) -> bool { __v.index() == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_Ok__bool_Err__TemporalError(
    __v: *const variant_Ok__bool_Err__TemporalError,
) -> bool {
    variant_Ok__bool_Err__TemporalError::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_Ok__f64_Err__TemporalError(__v: *const variant_Ok__f64_Err__TemporalError) -> bool {
    variant_Ok__f64_Err__TemporalError::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_Ok__isize_Err__TemporalError(
    __v: *const variant_Ok__isize_Err__TemporalError,
) -> bool {
    variant_Ok__isize_Err__TemporalError::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_Ok__i8_Err__TemporalError(__v: *const variant_Ok__i8_Err__TemporalError) -> bool {
    variant_Ok__i8_Err__TemporalError::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_Ok__string_Err__TemporalError(
    __v: *const variant_Ok__string_Err__TemporalError,
) -> bool {
    variant_Ok__string_Err__TemporalError::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_0af1(__v: *const variant_7873) -> bool { variant_7873::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_9de1(__v: *const variant_ba0a) -> bool { variant_ba0a::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_a61c(__v: *const variant_4cc7) -> bool { variant_4cc7::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_7db4(__v: *const variant_50c2) -> bool { variant_50c2::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_9dbc(__v: *const variant_94bb) -> bool { variant_94bb::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_cd9c(__v: *const variant_0b56) -> bool { variant_0b56::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_a7f0(__v: *const variant_f66e) -> bool { variant_f66e::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_64a2(__v: *const variant_217a) -> bool { variant_217a::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_2ce8(__v: *const variant_c8e2) -> bool { variant_c8e2::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_eadd(__v: *const variant_3d19) -> bool { variant_3d19::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_4f55(__v: *const variant_41cd) -> bool { variant_41cd::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_7bfb(__v: *const variant_315b) -> bool { variant_315b::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_ebbc(__v: *const variant_0772) -> bool { variant_0772::index(__v) == 0 }

#[inline]
pub unsafe fn __holds_alternative_0_Ok__TimeZone_0170(__v: *const variant_Ok__TimeZone_Err__TemporalError) -> bool {
    variant_Ok__TimeZone_Err__TemporalError::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_c7db(__v: *const variant_HistogramUpdate_4b84) -> bool {
    variant_HistogramUpdate_4b84::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_PageIterator_LargePageIterator(
    __v: variant_PageIterator_LargePageIterator,
) -> bool {
    __v.index() == 0
}

#[inline]
pub unsafe fn __holds_alternative_0_WasmValue_MessageTemplate(__v: *const variant_WasmValue_MessageTemplate) -> bool {
    variant_WasmValue_MessageTemplate::index(__v) == 0
}

#[inline]
pub unsafe fn __holds_alternative_1_i32_pair_Register_ValueKind(__v: variant_i32_pair_Register_ValueKind) -> bool {
    __v.index() == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_monostate_a244(__v: variant_monostate_1e5d) -> bool { __v.index() == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_Ok__bool_Err__TemporalError(
    __v: *const variant_Ok__bool_Err__TemporalError,
) -> bool {
    variant_Ok__bool_Err__TemporalError::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_Ok__f64_Err__TemporalError(__v: *const variant_Ok__f64_Err__TemporalError) -> bool {
    variant_Ok__f64_Err__TemporalError::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_Ok__isize_Err__TemporalError(
    __v: *const variant_Ok__isize_Err__TemporalError,
) -> bool {
    variant_Ok__isize_Err__TemporalError::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_Ok__i8_Err__TemporalError(__v: *const variant_Ok__i8_Err__TemporalError) -> bool {
    variant_Ok__i8_Err__TemporalError::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_Ok__string_Err__TemporalError(
    __v: *const variant_Ok__string_Err__TemporalError,
) -> bool {
    variant_Ok__string_Err__TemporalError::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_18ac(__v: *const variant_7873) -> bool { variant_7873::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_2a7f(__v: *const variant_ba0a) -> bool { variant_ba0a::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_7303(__v: *const variant_4cc7) -> bool { variant_4cc7::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_73f7(__v: *const variant_50c2) -> bool { variant_50c2::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_720a(__v: *const variant_94bb) -> bool { variant_94bb::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_a7d8(__v: *const variant_0b56) -> bool { variant_0b56::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_d786(__v: *const variant_f66e) -> bool { variant_f66e::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_6568(__v: *const variant_217a) -> bool { variant_217a::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_a3e4(__v: *const variant_c8e2) -> bool { variant_c8e2::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_0fb9(__v: *const variant_3d19) -> bool { variant_3d19::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_016c(__v: *const variant_315b) -> bool { variant_315b::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_cacb(__v: *const variant_0772) -> bool { variant_0772::index(__v) == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_Ok__TimeZone_fe82(__v: *const variant_Ok__TimeZone_Err__TemporalError) -> bool {
    variant_Ok__TimeZone_Err__TemporalError::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_b036(__v: *const variant_HistogramUpdate_4b84) -> bool {
    variant_HistogramUpdate_4b84::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_PageIterator_LargePageIterator(
    __v: variant_PageIterator_LargePageIterator,
) -> bool {
    __v.index() == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_Wildcard_afaa(__v: variant_Wildcard_4ba4) -> bool { __v.index() == 1 }

#[inline]
pub unsafe fn __Cr___holds_alternative_1_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1340_74001(
    __v: __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd,
) -> bool {
    __v.index() == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_Wildcard_0475(__v: variant_Wildcard_2477) -> bool { __v.index() == 1 }

#[inline]
pub unsafe fn __Cr___holds_alternative_1_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1340_640d7(
    __v: __Cr_variant_Wildcard_Kind_Kind_ptr_86831,
) -> bool {
    __v.index() == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_Wildcard_3ccc(__v: variant_Wildcard_de64) -> bool { __v.index() == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_Wildcard_e18e(__v: variant_Wildcard_OpIndex_OpIndex_ptr_f32) -> bool {
    __v.index() == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_Wildcard_OpIndex_OpIndex_ptr(__v: variant_Wildcard_OpIndex_OpIndex_ptr) -> bool {
    __v.index() == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_Wildcard_6454(__v: variant_Wildcard_OpIndex_OpIndex_ptr_u32) -> bool {
    __v.index() == 1
}

#[inline]
pub unsafe fn __holds_alternative_1_Wildcard_9e65(__v: variant_Wildcard_OpIndex_cb55) -> bool { __v.index() == 1 }

#[inline]
pub unsafe fn __holds_alternative_1_WasmValue_MessageTemplate(__v: *const variant_WasmValue_MessageTemplate) -> bool {
    variant_WasmValue_MessageTemplate::index(__v) == 1
}

#[inline]
pub unsafe fn __holds_alternative_2_monostate_c99d(__v: variant_monostate_1e5d) -> bool { __v.index() == 2 }

#[inline]
pub unsafe fn __holds_alternative_2_cbf3(__v: *const variant_HistogramUpdate_4b84) -> bool {
    variant_HistogramUpdate_4b84::index(__v) == 2
}

#[inline]
pub unsafe fn __holds_alternative_2_Wildcard_5e82(__v: variant_Wildcard_4ba4) -> bool { __v.index() == 2 }

#[inline]
pub unsafe fn __Cr___holds_alternative_2_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1340_ebb65(
    __v: __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd,
) -> bool {
    __v.index() == 2
}

#[inline]
pub unsafe fn __holds_alternative_2_Wildcard_70b6(__v: variant_Wildcard_2477) -> bool { __v.index() == 2 }

#[inline]
pub unsafe fn __Cr___holds_alternative_2_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1340_10741(
    __v: __Cr_variant_Wildcard_Kind_Kind_ptr_86831,
) -> bool {
    __v.index() == 2
}

#[inline]
pub unsafe fn __holds_alternative_2_Wildcard_9a46(__v: variant_Wildcard_de64) -> bool { __v.index() == 2 }

#[inline]
pub unsafe fn __holds_alternative_2_Wildcard_5f4c(__v: variant_Wildcard_OpIndex_OpIndex_ptr_f32) -> bool {
    __v.index() == 2
}

#[inline]
pub unsafe fn __holds_alternative_2_Wildcard_OpIndex_OpIndex_ptr(__v: variant_Wildcard_OpIndex_OpIndex_ptr) -> bool {
    __v.index() == 2
}

#[inline]
pub unsafe fn __holds_alternative_2_Wildcard_d99d(__v: variant_Wildcard_OpIndex_OpIndex_ptr_u32) -> bool {
    __v.index() == 2
}

#[inline]
pub unsafe fn __holds_alternative_2_Wildcard_bbe7(__v: variant_Wildcard_OpIndex_cb55) -> bool { __v.index() == 2 }

#[inline]
pub unsafe fn __holds_alternative_3_Wildcard_7cf0(__v: variant_Wildcard_OpIndex_OpIndex_ptr_f32) -> bool {
    __v.index() == 3
}

#[inline]
pub unsafe fn __holds_alternative_3_Wildcard_d6a9(__v: variant_Wildcard_OpIndex_OpIndex_ptr_u32) -> bool {
    __v.index() == 3
}

#[inline]
pub unsafe fn __holds_alternative_3_Wildcard_07b7(__v: variant_Wildcard_OpIndex_cb55) -> bool { __v.index() == 3 }

#[inline]
pub unsafe fn holds_alternative_monostate_2c3a(__v: variant_monostate_1e5d) -> bool {
    __holds_alternative_0_monostate_e6ad(__v)
}

#[inline]
pub unsafe fn holds_alternative_b0f3(__v: *const variant_Ok__bool_Err__TemporalError) -> bool {
    __holds_alternative_1_Ok__bool_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn holds_alternative_b5a8(__v: *const variant_Ok__f64_Err__TemporalError) -> bool {
    __holds_alternative_1_Ok__f64_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn holds_alternative_dc3d(__v: *const variant_Ok__isize_Err__TemporalError) -> bool {
    __holds_alternative_1_Ok__isize_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn holds_alternative_8b5e(__v: *const variant_Ok__i8_Err__TemporalError) -> bool {
    __holds_alternative_1_Ok__i8_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn holds_alternative_f724(__v: *const variant_Ok__string_Err__TemporalError) -> bool {
    __holds_alternative_1_Ok__string_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn holds_alternative_59fb(__v: *const variant_7873) -> bool { __holds_alternative_1_18ac(__v) }

#[inline]
pub unsafe fn holds_alternative_218b(__v: *const variant_ba0a) -> bool { __holds_alternative_1_2a7f(__v) }

#[inline]
pub unsafe fn holds_alternative_e1cd(__v: *const variant_4cc7) -> bool { __holds_alternative_1_7303(__v) }

#[inline]
pub unsafe fn holds_alternative_c4c6(__v: *const variant_50c2) -> bool { __holds_alternative_1_73f7(__v) }

#[inline]
pub unsafe fn holds_alternative_0bfd(__v: *const variant_94bb) -> bool { __holds_alternative_1_720a(__v) }

#[inline]
pub unsafe fn holds_alternative_37ed(__v: *const variant_0b56) -> bool { __holds_alternative_1_a7d8(__v) }

#[inline]
pub unsafe fn holds_alternative_4e9b(__v: *const variant_f66e) -> bool { __holds_alternative_1_d786(__v) }

#[inline]
pub unsafe fn holds_alternative_b6c8(__v: *const variant_217a) -> bool { __holds_alternative_1_6568(__v) }

#[inline]
pub unsafe fn holds_alternative_7673(__v: *const variant_c8e2) -> bool { __holds_alternative_1_a3e4(__v) }

#[inline]
pub unsafe fn holds_alternative_e520(__v: *const variant_3d19) -> bool { __holds_alternative_1_0fb9(__v) }

#[inline]
pub unsafe fn holds_alternative_8978(__v: *const variant_315b) -> bool { __holds_alternative_1_016c(__v) }

#[inline]
pub unsafe fn holds_alternative_cd9b(__v: *const variant_0772) -> bool { __holds_alternative_1_cacb(__v) }

#[inline]
pub unsafe fn holds_alternative_a90b(__v: *const variant_Ok__TimeZone_Err__TemporalError) -> bool {
    __holds_alternative_1_Ok__TimeZone_fe82(__v)
}

#[inline]
pub unsafe fn holds_alternative_Ok__bool_4cd9(__v: *const variant_Ok__bool_Err__TemporalError) -> bool {
    __holds_alternative_0_Ok__bool_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn holds_alternative_Ok__f64_Ok__f64_52c6(__v: *const variant_Ok__f64_Err__TemporalError) -> bool {
    __holds_alternative_0_Ok__f64_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn holds_alternative_Ok__isize_2c10(__v: *const variant_Ok__isize_Err__TemporalError) -> bool {
    __holds_alternative_0_Ok__isize_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn holds_alternative_Ok__i8_Ok__i8_Err__TemporalError(
    __v: *const variant_Ok__i8_Err__TemporalError,
) -> bool {
    __holds_alternative_0_Ok__i8_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn holds_alternative_Ok__string_fcb7(__v: *const variant_Ok__string_Err__TemporalError) -> bool {
    __holds_alternative_0_Ok__string_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn holds_alternative_4bfe(__v: *const variant_7873) -> bool { __holds_alternative_0_0af1(__v) }

#[inline]
pub unsafe fn holds_alternative_b2b6(__v: *const variant_ba0a) -> bool { __holds_alternative_0_9de1(__v) }

#[inline]
pub unsafe fn holds_alternative_1455(__v: *const variant_4cc7) -> bool { __holds_alternative_0_a61c(__v) }

#[inline]
pub unsafe fn holds_alternative_e234(__v: *const variant_50c2) -> bool { __holds_alternative_0_7db4(__v) }

#[inline]
pub unsafe fn holds_alternative_b57e(__v: *const variant_94bb) -> bool { __holds_alternative_0_9dbc(__v) }

#[inline]
pub unsafe fn holds_alternative_1b97(__v: *const variant_0b56) -> bool { __holds_alternative_0_cd9c(__v) }

#[inline]
pub unsafe fn holds_alternative_5f04(__v: *const variant_f66e) -> bool { __holds_alternative_0_a7f0(__v) }

#[inline]
pub unsafe fn holds_alternative_3604(__v: *const variant_217a) -> bool { __holds_alternative_0_64a2(__v) }

#[inline]
pub unsafe fn holds_alternative_d070(__v: *const variant_c8e2) -> bool { __holds_alternative_0_2ce8(__v) }

#[inline]
pub unsafe fn holds_alternative_7f30(__v: *const variant_3d19) -> bool { __holds_alternative_0_eadd(__v) }

#[inline]
pub unsafe fn holds_alternative_a89c(__v: *const variant_41cd) -> bool { __holds_alternative_0_4f55(__v) }

#[inline]
pub unsafe fn holds_alternative_d40c(__v: *const variant_315b) -> bool { __holds_alternative_0_7bfb(__v) }

#[inline]
pub unsafe fn holds_alternative_e063(__v: *const variant_0772) -> bool { __holds_alternative_0_ebbc(__v) }

#[inline]
pub unsafe fn holds_alternative_Ok__TimeZone_3ee3(__v: *const variant_Ok__TimeZone_Err__TemporalError) -> bool {
    __holds_alternative_0_Ok__TimeZone_0170(__v)
}

#[inline]
pub unsafe fn holds_alternative_MessageTemplate_5c34(__v: *const variant_WasmValue_MessageTemplate) -> bool {
    __holds_alternative_1_WasmValue_MessageTemplate(__v)
}

#[inline]
pub unsafe fn __generic_get_0_53c9(__v: *mut variant_Ok__bool_Err__TemporalError) -> *mut Ok__bool {
    if !__holds_alternative_0_Ok__bool_Err__TemporalError(__v) {
        if variant_Ok__bool_Err__TemporalError::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_b835(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_b0ec(__v: *mut variant_Ok__f64_Err__TemporalError) -> *mut Ok__f64 {
    if !__holds_alternative_0_Ok__f64_Err__TemporalError(__v) {
        if variant_Ok__f64_Err__TemporalError::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_17bb(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_dff8(__v: *mut variant_Ok__isize_Err__TemporalError) -> *mut Ok__isize {
    if !__holds_alternative_0_Ok__isize_Err__TemporalError(__v) {
        if variant_Ok__isize_Err__TemporalError::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_825b(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_e960(__v: *mut variant_Ok__i8_Err__TemporalError) -> *mut Ok__i8 {
    if !__holds_alternative_0_Ok__i8_Err__TemporalError(__v) {
        if variant_Ok__i8_Err__TemporalError::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_c58b(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_3d1b(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut Ok__string {
    if !__holds_alternative_0_Ok__string_Err__TemporalError(__v) {
        if variant_Ok__string_Err__TemporalError::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_3418(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_4cb9(__v: *mut variant_7873) -> *mut Ok__unique_ptr_Duration {
    if !__holds_alternative_0_0af1(__v) {
        if variant_7873::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_06aa(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_935f(__v: *mut variant_ba0a) -> *mut Ok__unique_ptr_Instant {
    if !__holds_alternative_0_9de1(__v) {
        if variant_ba0a::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_73b5(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_026e(__v: *mut variant_4cc7) -> *mut Ok__unique_ptr_ParsedDate {
    if !__holds_alternative_0_a61c(__v) {
        if variant_4cc7::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_1083(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_6434(__v: *mut variant_50c2) -> *mut Ok__unique_ptr_ParsedDateTime {
    if !__holds_alternative_0_7db4(__v) {
        if variant_50c2::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_e0a8(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_0415(__v: *mut variant_94bb) -> *mut Ok__unique_ptr_ParsedZonedDateTime {
    if !__holds_alternative_0_9dbc(__v) {
        if variant_94bb::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_9f34(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_f553(__v: *mut variant_0b56) -> *mut Ok__unique_ptr_PlainDate {
    if !__holds_alternative_0_cd9c(__v) {
        if variant_0b56::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_84dd(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_9fa8(__v: *mut variant_f66e) -> *mut Ok__unique_ptr_PlainDateTime {
    if !__holds_alternative_0_a7f0(__v) {
        if variant_f66e::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_237e(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_5cce(__v: *mut variant_217a) -> *mut Ok__unique_ptr_PlainMonthDay {
    if !__holds_alternative_0_64a2(__v) {
        if variant_217a::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_4c9a(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_06d9(__v: *mut variant_c8e2) -> *mut Ok__unique_ptr_PlainTime {
    if !__holds_alternative_0_2ce8(__v) {
        if variant_c8e2::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_b021(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_37f5(__v: *mut variant_3d19) -> *mut Ok__unique_ptr_PlainYearMonth {
    if !__holds_alternative_0_eadd(__v) {
        if variant_3d19::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_d442(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_13b5(__v: *mut variant_41cd) -> *mut Ok__unique_ptr_Provider {
    if !__holds_alternative_0_4f55(__v) {
        if variant_41cd::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_f8b2(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_f68c(__v: *mut variant_315b) -> *mut Ok__unique_ptr_ZonedDateTime {
    if !__holds_alternative_0_7bfb(__v) {
        if variant_315b::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_9273(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_850c(__v: *mut variant_0772) -> *mut Ok__OwnedRelativeTo {
    if !__holds_alternative_0_ebbc(__v) {
        if variant_0772::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_fb02(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_139b(__v: *mut variant_Ok__TimeZone_Err__TemporalError) -> *mut Ok__TimeZone {
    if !__holds_alternative_0_Ok__TimeZone_0170(__v) {
        if variant_Ok__TimeZone_Err__TemporalError::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_de3e(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_dc08(__v: *mut variant_PageIterator_LargePageIterator) -> *mut PageIterator {
    if !__holds_alternative_0_PageIterator_LargePageIterator(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_d08f(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_0_e83f(__v: *mut variant_WasmValue_MessageTemplate) -> *mut WasmValue {
    if !__holds_alternative_0_WasmValue_MessageTemplate(__v) {
        if variant_WasmValue_MessageTemplate::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_0_00b3(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_2c8e(__v: *const variant_monostate_1e5d) -> *const CompareOperationHint {
    if !__holds_alternative_1_monostate_a244(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_1_01a8(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_4680(__v: *mut variant_i32_pair_Register_ValueKind) -> *mut pair_Register_ValueKind {
    if !__holds_alternative_1_i32_pair_Register_ValueKind(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_a4c5(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_1c34(__v: *mut variant_Ok__bool_Err__TemporalError) -> *mut Err__TemporalError {
    if !__holds_alternative_1_Ok__bool_Err__TemporalError(__v) {
        if variant_Ok__bool_Err__TemporalError::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_4a04(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_1199(__v: *mut variant_Ok__f64_Err__TemporalError) -> *mut Err__TemporalError {
    if !__holds_alternative_1_Ok__f64_Err__TemporalError(__v) {
        if variant_Ok__f64_Err__TemporalError::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_30ed(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_f8e1(__v: *mut variant_Ok__isize_Err__TemporalError) -> *mut Err__TemporalError {
    if !__holds_alternative_1_Ok__isize_Err__TemporalError(__v) {
        if variant_Ok__isize_Err__TemporalError::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_7276(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_a609(__v: *mut variant_Ok__i8_Err__TemporalError) -> *mut Err__TemporalError {
    if !__holds_alternative_1_Ok__i8_Err__TemporalError(__v) {
        if variant_Ok__i8_Err__TemporalError::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_0e9a(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_3efa(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut Err__TemporalError {
    if !__holds_alternative_1_Ok__string_Err__TemporalError(__v) {
        if variant_Ok__string_Err__TemporalError::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_5f59(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_f5a6(__v: *mut variant_7873) -> *mut Err__TemporalError {
    if !__holds_alternative_1_18ac(__v) {
        if variant_7873::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_2414(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_c35b(__v: *mut variant_ba0a) -> *mut Err__TemporalError {
    if !__holds_alternative_1_2a7f(__v) {
        if variant_ba0a::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_1f13(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_c63b(__v: *mut variant_4cc7) -> *mut Err__TemporalError {
    if !__holds_alternative_1_7303(__v) {
        if variant_4cc7::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_b9c0(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_4d8c(__v: *mut variant_50c2) -> *mut Err__TemporalError {
    if !__holds_alternative_1_73f7(__v) {
        if variant_50c2::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_6a5b(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_a6fc(__v: *mut variant_94bb) -> *mut Err__TemporalError {
    if !__holds_alternative_1_720a(__v) {
        if variant_94bb::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_4284(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_a815(__v: *mut variant_0b56) -> *mut Err__TemporalError {
    if !__holds_alternative_1_a7d8(__v) {
        if variant_0b56::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_2027(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_55ce(__v: *mut variant_f66e) -> *mut Err__TemporalError {
    if !__holds_alternative_1_d786(__v) {
        if variant_f66e::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_5600(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_096b(__v: *mut variant_217a) -> *mut Err__TemporalError {
    if !__holds_alternative_1_6568(__v) {
        if variant_217a::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_3069(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_de3d(__v: *mut variant_c8e2) -> *mut Err__TemporalError {
    if !__holds_alternative_1_a3e4(__v) {
        if variant_c8e2::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_9199(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_282c(__v: *mut variant_3d19) -> *mut Err__TemporalError {
    if !__holds_alternative_1_0fb9(__v) {
        if variant_3d19::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_0795(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_4a84(__v: *mut variant_315b) -> *mut Err__TemporalError {
    if !__holds_alternative_1_016c(__v) {
        if variant_315b::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_447b(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_abf8(__v: *mut variant_0772) -> *mut Err__TemporalError {
    if !__holds_alternative_1_cacb(__v) {
        if variant_0772::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_95b4(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_d2be(__v: *mut variant_Ok__TimeZone_Err__TemporalError) -> *mut Err__TemporalError {
    if !__holds_alternative_1_Ok__TimeZone_fe82(__v) {
        if variant_Ok__TimeZone_Err__TemporalError::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_535b(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_aa00(__v: *mut variant_PageIterator_LargePageIterator) -> *mut LargePageIterator {
    if !__holds_alternative_1_PageIterator_LargePageIterator(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_390f(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_aee6(__v: *mut variant_Wildcard_4ba4) -> *mut ChangeOp_Assumption {
    if !__holds_alternative_1_Wildcard_afaa(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_3a15(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_c2e1(__v: *mut __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd) -> *mut ChangeOp_Kind {
    if !__Cr___holds_alternative_1_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1340_74001(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_70f4(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_433a(__v: *mut variant_Wildcard_2477) -> *mut RegisterRepresentation {
    if !__holds_alternative_1_Wildcard_0475(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_d6ba(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_7b36(__v: *mut __Cr_variant_Wildcard_Kind_Kind_ptr_86831) -> *mut WordBinopOp_Kind {
    if !__Cr___holds_alternative_1_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1340_640d7(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_0157(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_3af5(__v: *mut variant_Wildcard_de64) -> *mut WordRepresentation {
    if !__holds_alternative_1_Wildcard_3ccc(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_9401(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_aa02(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_f32) -> *mut OpIndex {
    if !__holds_alternative_1_Wildcard_e18e(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_c613(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_48c9(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr) -> *mut OpIndex {
    if !__holds_alternative_1_Wildcard_OpIndex_OpIndex_ptr(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_d189(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_6857(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_u32) -> *mut OpIndex {
    if !__holds_alternative_1_Wildcard_6454(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_acb4(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_a577(__v: *mut variant_Wildcard_OpIndex_cb55) -> *mut OpIndex {
    if !__holds_alternative_1_Wildcard_9e65(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_92cf(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_1_9f9c(__v: *mut variant_WasmValue_MessageTemplate) -> *mut MessageTemplate {
    if !__holds_alternative_1_WasmValue_MessageTemplate(__v) {
        if variant_WasmValue_MessageTemplate::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_1_0d99(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_e915(__v: *const variant_monostate_1e5d) -> *const BinaryOperationHint {
    if !__holds_alternative_2_monostate_c99d(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_58e7(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_7277(
    __v: *const variant_HistogramUpdate_4b84,
) -> *const DelayedCounterUpdates_StatsCounterUpdate {
    if !__holds_alternative_2_cbf3(__v) {
        if variant_HistogramUpdate_4b84::valueless_by_exception(__v) {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw const (*__access___variant::__get_alt_2_6700(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_272f(__v: *mut variant_Wildcard_4ba4) -> *mut *mut ChangeOp_Assumption {
    if !__holds_alternative_2_Wildcard_5e82(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_055a(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_ab80(__v: *mut __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd) -> *mut *mut ChangeOp_Kind {
    if !__Cr___holds_alternative_2_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1340_ebb65(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_d5ad(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_00c5(__v: *mut variant_Wildcard_2477) -> *mut *mut RegisterRepresentation {
    if !__holds_alternative_2_Wildcard_70b6(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_ee97(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_1ed8(__v: *mut __Cr_variant_Wildcard_Kind_Kind_ptr_86831) -> *mut *mut WordBinopOp_Kind {
    if !__Cr___holds_alternative_2_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1340_10741(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_26ac(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_718e(__v: *mut variant_Wildcard_de64) -> *mut *mut WordRepresentation {
    if !__holds_alternative_2_Wildcard_9a46(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_be35(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_164c(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_f32) -> *mut *mut OpIndex {
    if !__holds_alternative_2_Wildcard_5f4c(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_d63b(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_829c(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr) -> *mut *mut OpIndex {
    if !__holds_alternative_2_Wildcard_OpIndex_OpIndex_ptr(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_75e6(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_d4ca(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_u32) -> *mut *mut OpIndex {
    if !__holds_alternative_2_Wildcard_d99d(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_17fc(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_2_3768(__v: *mut variant_Wildcard_OpIndex_cb55) -> *mut *mut OpIndex {
    if !__holds_alternative_2_Wildcard_bbe7(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_2_53be(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_4f40(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_f32) -> *mut f32 {
    if !__holds_alternative_3_Wildcard_7cf0(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_3_3a32(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_f90b(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_u32) -> *mut u32 {
    if !__holds_alternative_3_Wildcard_d6a9(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_3_2123(__v)).__value
}

#[inline]
pub unsafe fn __generic_get_3_2f46(__v: *mut variant_Wildcard_OpIndex_cb55) -> *mut usize {
    if !__holds_alternative_3_Wildcard_07b7(*__v) {
        if (*__v).valueless_by_exception() {
            __throw_bad_variant_access(c"std::get: variant is valueless".as_ptr());
        }
        __throw_bad_variant_access(c"std::get: wrong alternative for variant".as_ptr());
    }
    &raw mut (*__access___variant::__get_alt_3_fac0(__v)).__value
}

#[inline]
pub unsafe fn get_0_PageIterator_LargePageIterator(
    __v: *mut variant_PageIterator_LargePageIterator,
) -> *mut PageIterator {
    __generic_get_0_dc08(__v)
}

#[inline]
pub unsafe fn get_0_WasmValue_MessageTemplate(__v: *mut variant_WasmValue_MessageTemplate) -> *mut WasmValue {
    __generic_get_0_e83f(__v)
}

#[inline]
pub unsafe fn get_1_i32_pair_Register_ValueKind(
    __v: *mut variant_i32_pair_Register_ValueKind,
) -> *mut pair_Register_ValueKind {
    __generic_get_1_4680(__v)
}

#[inline]
pub unsafe fn get_1_PageIterator_LargePageIterator(
    __v: *mut variant_PageIterator_LargePageIterator,
) -> *mut LargePageIterator {
    __generic_get_1_aa00(__v)
}

#[inline]
pub unsafe fn get_1_Wildcard_b804(__v: *mut variant_Wildcard_4ba4) -> *mut ChangeOp_Assumption {
    __generic_get_1_aee6(__v)
}

#[inline]
pub unsafe fn __Cr_get_1_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1362_bb2a2(
    __v: *mut __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd,
) -> *mut ChangeOp_Kind {
    __generic_get_1_c2e1(__v)
}

#[inline]
pub unsafe fn get_1_Wildcard_fd5c(__v: *mut variant_Wildcard_2477) -> *mut RegisterRepresentation {
    __generic_get_1_433a(__v)
}

#[inline]
pub unsafe fn __Cr_get_1_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1362_3fc70(
    __v: *mut __Cr_variant_Wildcard_Kind_Kind_ptr_86831,
) -> *mut WordBinopOp_Kind {
    __generic_get_1_7b36(__v)
}

#[inline]
pub unsafe fn get_1_Wildcard_95a0(__v: *mut variant_Wildcard_de64) -> *mut WordRepresentation {
    __generic_get_1_3af5(__v)
}

#[inline]
pub unsafe fn get_1_Wildcard_c3ab(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_f32) -> *mut OpIndex {
    __generic_get_1_aa02(__v)
}

#[inline]
pub unsafe fn get_1_Wildcard_OpIndex_OpIndex_ptr(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr) -> *mut OpIndex {
    __generic_get_1_48c9(__v)
}

#[inline]
pub unsafe fn get_1_Wildcard_ab03(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_u32) -> *mut OpIndex {
    __generic_get_1_6857(__v)
}

#[inline]
pub unsafe fn get_1_Wildcard_6617(__v: *mut variant_Wildcard_OpIndex_cb55) -> *mut OpIndex { __generic_get_1_a577(__v) }

#[inline]
pub unsafe fn get_1_WasmValue_MessageTemplate(__v: *mut variant_WasmValue_MessageTemplate) -> *mut MessageTemplate {
    __generic_get_1_9f9c(__v)
}

#[inline]
pub unsafe fn get_2_Wildcard_3095(__v: *mut variant_Wildcard_4ba4) -> *mut *mut ChangeOp_Assumption {
    __generic_get_2_272f(__v)
}

#[inline]
pub unsafe fn __Cr_get_2_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1362_f42df(
    __v: *mut __Cr_variant_Wildcard_Kind_Kind_ptr_8adcd,
) -> *mut *mut ChangeOp_Kind {
    __generic_get_2_ab80(__v)
}

#[inline]
pub unsafe fn get_2_Wildcard_a219(__v: *mut variant_Wildcard_2477) -> *mut *mut RegisterRepresentation {
    __generic_get_2_00c5(__v)
}

#[inline]
pub unsafe fn __Cr_get_2_Wildcard_Kind_Kind_ptr_variant_Wildcard_Kind_Kind_ptr_ref_1362_d1eca(
    __v: *mut __Cr_variant_Wildcard_Kind_Kind_ptr_86831,
) -> *mut *mut WordBinopOp_Kind {
    __generic_get_2_1ed8(__v)
}

#[inline]
pub unsafe fn get_2_Wildcard_80fd(__v: *mut variant_Wildcard_de64) -> *mut *mut WordRepresentation {
    __generic_get_2_718e(__v)
}

#[inline]
pub unsafe fn get_2_Wildcard_d127(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_f32) -> *mut *mut OpIndex {
    __generic_get_2_164c(__v)
}

#[inline]
pub unsafe fn get_2_Wildcard_OpIndex_OpIndex_ptr(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr) -> *mut *mut OpIndex {
    __generic_get_2_829c(__v)
}

#[inline]
pub unsafe fn get_2_Wildcard_8232(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_u32) -> *mut *mut OpIndex {
    __generic_get_2_d4ca(__v)
}

#[inline]
pub unsafe fn get_2_Wildcard_4083(__v: *mut variant_Wildcard_OpIndex_cb55) -> *mut *mut OpIndex {
    __generic_get_2_3768(__v)
}

#[inline]
pub unsafe fn get_3_Wildcard_483b(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_f32) -> *mut f32 {
    __generic_get_3_4f40(__v)
}

#[inline]
pub unsafe fn get_3_Wildcard_2683(__v: *mut variant_Wildcard_OpIndex_OpIndex_ptr_u32) -> *mut u32 {
    __generic_get_3_f90b(__v)
}

#[inline]
pub unsafe fn get_3_Wildcard_a7f3(__v: *mut variant_Wildcard_OpIndex_cb55) -> *mut usize { __generic_get_3_2f46(__v) }

#[inline]
pub unsafe fn get_0_Ok__bool_Err__TemporalError(__v: *mut variant_Ok__bool_Err__TemporalError) -> *mut Ok__bool {
    __generic_get_0_53c9(__v)
}

#[inline]
pub unsafe fn get_0_Ok__f64_Err__TemporalError(__v: *mut variant_Ok__f64_Err__TemporalError) -> *mut Ok__f64 {
    __generic_get_0_b0ec(__v)
}

#[inline]
pub unsafe fn get_0_Ok__isize_Err__TemporalError(__v: *mut variant_Ok__isize_Err__TemporalError) -> *mut Ok__isize {
    __generic_get_0_dff8(__v)
}

#[inline]
pub unsafe fn get_0_Ok__i8_Err__TemporalError(__v: *mut variant_Ok__i8_Err__TemporalError) -> *mut Ok__i8 {
    __generic_get_0_e960(__v)
}

#[inline]
pub unsafe fn get_0_Ok__string_Err__TemporalError(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut Ok__string {
    __generic_get_0_3d1b(__v)
}

#[inline]
pub unsafe fn get_0_afb2(__v: *mut variant_7873) -> *mut Ok__unique_ptr_Duration { __generic_get_0_4cb9(__v) }

#[inline]
pub unsafe fn get_0_fbf0(__v: *mut variant_ba0a) -> *mut Ok__unique_ptr_Instant { __generic_get_0_935f(__v) }

#[inline]
pub unsafe fn get_0_c44c(__v: *mut variant_4cc7) -> *mut Ok__unique_ptr_ParsedDate { __generic_get_0_026e(__v) }

#[inline]
pub unsafe fn get_0_12ea(__v: *mut variant_50c2) -> *mut Ok__unique_ptr_ParsedDateTime { __generic_get_0_6434(__v) }

#[inline]
pub unsafe fn get_0_c965(__v: *mut variant_94bb) -> *mut Ok__unique_ptr_ParsedZonedDateTime {
    __generic_get_0_0415(__v)
}

#[inline]
pub unsafe fn get_0_99d7(__v: *mut variant_0b56) -> *mut Ok__unique_ptr_PlainDate { __generic_get_0_f553(__v) }

#[inline]
pub unsafe fn get_0_5340(__v: *mut variant_f66e) -> *mut Ok__unique_ptr_PlainDateTime { __generic_get_0_9fa8(__v) }

#[inline]
pub unsafe fn get_0_1386(__v: *mut variant_217a) -> *mut Ok__unique_ptr_PlainMonthDay { __generic_get_0_5cce(__v) }

#[inline]
pub unsafe fn get_0_1c52(__v: *mut variant_c8e2) -> *mut Ok__unique_ptr_PlainTime { __generic_get_0_06d9(__v) }

#[inline]
pub unsafe fn get_0_c9e9(__v: *mut variant_3d19) -> *mut Ok__unique_ptr_PlainYearMonth { __generic_get_0_37f5(__v) }

#[inline]
pub unsafe fn get_0_d106(__v: *mut variant_41cd) -> *mut Ok__unique_ptr_Provider { __generic_get_0_13b5(__v) }

#[inline]
pub unsafe fn get_0_508f(__v: *mut variant_315b) -> *mut Ok__unique_ptr_ZonedDateTime { __generic_get_0_f68c(__v) }

#[inline]
pub unsafe fn get_0_30c9(__v: *mut variant_0772) -> *mut Ok__OwnedRelativeTo { __generic_get_0_850c(__v) }

#[inline]
pub unsafe fn get_0_Ok__TimeZone_0860(__v: *mut variant_Ok__TimeZone_Err__TemporalError) -> *mut Ok__TimeZone {
    __generic_get_0_139b(__v)
}

#[inline]
pub unsafe fn get_1_Ok__bool_Err__TemporalError(
    __v: *mut variant_Ok__bool_Err__TemporalError,
) -> *mut Err__TemporalError {
    __generic_get_1_1c34(__v)
}

#[inline]
pub unsafe fn get_1_Ok__f64_Err__TemporalError(
    __v: *mut variant_Ok__f64_Err__TemporalError,
) -> *mut Err__TemporalError {
    __generic_get_1_1199(__v)
}

#[inline]
pub unsafe fn get_1_Ok__isize_Err__TemporalError(
    __v: *mut variant_Ok__isize_Err__TemporalError,
) -> *mut Err__TemporalError {
    __generic_get_1_f8e1(__v)
}

#[inline]
pub unsafe fn get_1_Ok__i8_Err__TemporalError(__v: *mut variant_Ok__i8_Err__TemporalError) -> *mut Err__TemporalError {
    __generic_get_1_a609(__v)
}

#[inline]
pub unsafe fn get_1_Ok__string_Err__TemporalError(
    __v: *mut variant_Ok__string_Err__TemporalError,
) -> *mut Err__TemporalError {
    __generic_get_1_3efa(__v)
}

#[inline]
pub unsafe fn get_1_a773(__v: *mut variant_7873) -> *mut Err__TemporalError { __generic_get_1_f5a6(__v) }

#[inline]
pub unsafe fn get_1_28e1(__v: *mut variant_ba0a) -> *mut Err__TemporalError { __generic_get_1_c35b(__v) }

#[inline]
pub unsafe fn get_1_3a90(__v: *mut variant_4cc7) -> *mut Err__TemporalError { __generic_get_1_c63b(__v) }

#[inline]
pub unsafe fn get_1_6a07(__v: *mut variant_50c2) -> *mut Err__TemporalError { __generic_get_1_4d8c(__v) }

#[inline]
pub unsafe fn get_1_74b6(__v: *mut variant_94bb) -> *mut Err__TemporalError { __generic_get_1_a6fc(__v) }

#[inline]
pub unsafe fn get_1_bc0c(__v: *mut variant_0b56) -> *mut Err__TemporalError { __generic_get_1_a815(__v) }

#[inline]
pub unsafe fn get_1_555f(__v: *mut variant_f66e) -> *mut Err__TemporalError { __generic_get_1_55ce(__v) }

#[inline]
pub unsafe fn get_1_5768(__v: *mut variant_217a) -> *mut Err__TemporalError { __generic_get_1_096b(__v) }

#[inline]
pub unsafe fn get_1_51e5(__v: *mut variant_c8e2) -> *mut Err__TemporalError { __generic_get_1_de3d(__v) }

#[inline]
pub unsafe fn get_1_451d(__v: *mut variant_3d19) -> *mut Err__TemporalError { __generic_get_1_282c(__v) }

#[inline]
pub unsafe fn get_1_cfdc(__v: *mut variant_315b) -> *mut Err__TemporalError { __generic_get_1_4a84(__v) }

#[inline]
pub unsafe fn get_1_5b1d(__v: *mut variant_0772) -> *mut Err__TemporalError { __generic_get_1_abf8(__v) }

#[inline]
pub unsafe fn get_1_Ok__TimeZone_2a02(__v: *mut variant_Ok__TimeZone_Err__TemporalError) -> *mut Err__TemporalError {
    __generic_get_1_d2be(__v)
}

#[inline]
pub unsafe fn get_1_monostate_fd03(__v: *const variant_monostate_1e5d) -> *const CompareOperationHint {
    __generic_get_1_2c8e(__v)
}

#[inline]
pub unsafe fn get_2_monostate_a9e1(__v: *const variant_monostate_1e5d) -> *const BinaryOperationHint {
    __generic_get_2_e915(__v)
}

#[inline]
pub unsafe fn get_2_b4cb(__v: *const variant_HistogramUpdate_4b84) -> *const DelayedCounterUpdates_StatsCounterUpdate {
    __generic_get_2_7277(__v)
}

#[inline]
pub unsafe fn get_d1e7(__v: *mut variant_i32_pair_Register_ValueKind) -> *mut pair_Register_ValueKind {
    get_1_i32_pair_Register_ValueKind(__v)
}

#[inline]
pub unsafe fn get_MessageTemplate_d18e(__v: *mut variant_WasmValue_MessageTemplate) -> *mut MessageTemplate {
    get_1_WasmValue_MessageTemplate(__v)
}

#[inline]
pub unsafe fn get_02cc(__v: *mut variant_PageIterator_LargePageIterator) -> *mut LargePageIterator {
    get_1_PageIterator_LargePageIterator(__v)
}

#[inline]
pub unsafe fn get_PageIterator_e16c(__v: *mut variant_PageIterator_LargePageIterator) -> *mut PageIterator {
    get_0_PageIterator_LargePageIterator(__v)
}

#[inline]
pub unsafe fn get_WasmValue_7ef3(__v: *mut variant_WasmValue_MessageTemplate) -> *mut WasmValue {
    get_0_WasmValue_MessageTemplate(__v)
}

#[inline]
pub unsafe fn get_2629(__v: *mut variant_Ok__bool_Err__TemporalError) -> *mut Err__TemporalError {
    get_1_Ok__bool_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn get_a36d(__v: *mut variant_Ok__f64_Err__TemporalError) -> *mut Err__TemporalError {
    get_1_Ok__f64_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn get_bb56(__v: *mut variant_Ok__isize_Err__TemporalError) -> *mut Err__TemporalError {
    get_1_Ok__isize_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn get_a1e8(__v: *mut variant_Ok__i8_Err__TemporalError) -> *mut Err__TemporalError {
    get_1_Ok__i8_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn get_6e35(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut Err__TemporalError {
    get_1_Ok__string_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn get_0fc3(__v: *mut variant_7873) -> *mut Err__TemporalError { get_1_a773(__v) }

#[inline]
pub unsafe fn get_379d(__v: *mut variant_ba0a) -> *mut Err__TemporalError { get_1_28e1(__v) }

#[inline]
pub unsafe fn get_e322(__v: *mut variant_4cc7) -> *mut Err__TemporalError { get_1_3a90(__v) }

#[inline]
pub unsafe fn get_da6c(__v: *mut variant_50c2) -> *mut Err__TemporalError { get_1_6a07(__v) }

#[inline]
pub unsafe fn get_cd09(__v: *mut variant_94bb) -> *mut Err__TemporalError { get_1_74b6(__v) }

#[inline]
pub unsafe fn get_5836(__v: *mut variant_0b56) -> *mut Err__TemporalError { get_1_bc0c(__v) }

#[inline]
pub unsafe fn get_1a19(__v: *mut variant_f66e) -> *mut Err__TemporalError { get_1_555f(__v) }

#[inline]
pub unsafe fn get_102a(__v: *mut variant_217a) -> *mut Err__TemporalError { get_1_5768(__v) }

#[inline]
pub unsafe fn get_98df(__v: *mut variant_c8e2) -> *mut Err__TemporalError { get_1_51e5(__v) }

#[inline]
pub unsafe fn get_cde8(__v: *mut variant_3d19) -> *mut Err__TemporalError { get_1_451d(__v) }

#[inline]
pub unsafe fn get_b585(__v: *mut variant_315b) -> *mut Err__TemporalError { get_1_cfdc(__v) }

#[inline]
pub unsafe fn get_186d(__v: *mut variant_0772) -> *mut Err__TemporalError { get_1_5b1d(__v) }

#[inline]
pub unsafe fn get_9bf9(__v: *mut variant_Ok__TimeZone_Err__TemporalError) -> *mut Err__TemporalError {
    get_1_Ok__TimeZone_2a02(__v)
}

#[inline]
pub unsafe fn get_Ok__bool_f708(__v: *mut variant_Ok__bool_Err__TemporalError) -> *mut Ok__bool {
    get_0_Ok__bool_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn get_Ok__f64_Ok__f64_b210(__v: *mut variant_Ok__f64_Err__TemporalError) -> *mut Ok__f64 {
    get_0_Ok__f64_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn get_Ok__isize_3037(__v: *mut variant_Ok__isize_Err__TemporalError) -> *mut Ok__isize {
    get_0_Ok__isize_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn get_Ok__i8_Ok__i8_Err__TemporalError(__v: *mut variant_Ok__i8_Err__TemporalError) -> *mut Ok__i8 {
    get_0_Ok__i8_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn get_Ok__string_a23e(__v: *mut variant_Ok__string_Err__TemporalError) -> *mut Ok__string {
    get_0_Ok__string_Err__TemporalError(__v)
}

#[inline]
pub unsafe fn get_0ec8(__v: *mut variant_7873) -> *mut Ok__unique_ptr_Duration { get_0_afb2(__v) }

#[inline]
pub unsafe fn get_1bb8(__v: *mut variant_ba0a) -> *mut Ok__unique_ptr_Instant { get_0_fbf0(__v) }

#[inline]
pub unsafe fn get_b8c5(__v: *mut variant_4cc7) -> *mut Ok__unique_ptr_ParsedDate { get_0_c44c(__v) }

#[inline]
pub unsafe fn get_d90f(__v: *mut variant_50c2) -> *mut Ok__unique_ptr_ParsedDateTime { get_0_12ea(__v) }

#[inline]
pub unsafe fn get_63a5(__v: *mut variant_94bb) -> *mut Ok__unique_ptr_ParsedZonedDateTime { get_0_c965(__v) }

#[inline]
pub unsafe fn get_048e(__v: *mut variant_0b56) -> *mut Ok__unique_ptr_PlainDate { get_0_99d7(__v) }

#[inline]
pub unsafe fn get_93bb(__v: *mut variant_f66e) -> *mut Ok__unique_ptr_PlainDateTime { get_0_5340(__v) }

#[inline]
pub unsafe fn get_ad7d(__v: *mut variant_217a) -> *mut Ok__unique_ptr_PlainMonthDay { get_0_1386(__v) }

#[inline]
pub unsafe fn get_6d80(__v: *mut variant_c8e2) -> *mut Ok__unique_ptr_PlainTime { get_0_1c52(__v) }

#[inline]
pub unsafe fn get_0b02(__v: *mut variant_3d19) -> *mut Ok__unique_ptr_PlainYearMonth { get_0_c9e9(__v) }

#[inline]
pub unsafe fn get_b491(__v: *mut variant_41cd) -> *mut Ok__unique_ptr_Provider { get_0_d106(__v) }

#[inline]
pub unsafe fn get_9886(__v: *mut variant_315b) -> *mut Ok__unique_ptr_ZonedDateTime { get_0_508f(__v) }

#[inline]
pub unsafe fn get_e665(__v: *mut variant_0772) -> *mut Ok__OwnedRelativeTo { get_0_30c9(__v) }

#[inline]
pub unsafe fn get_Ok__TimeZone_e80b(__v: *mut variant_Ok__TimeZone_Err__TemporalError) -> *mut Ok__TimeZone {
    get_0_Ok__TimeZone_0860(__v)
}

#[inline]
pub unsafe fn get_c176(__v: *const variant_monostate_1e5d) -> *const BinaryOperationHint { get_2_monostate_a9e1(__v) }

#[inline]
pub unsafe fn get_09a7(__v: *const variant_monostate_1e5d) -> *const CompareOperationHint { get_1_monostate_fd03(__v) }

#[inline]
pub unsafe fn get_d4c6(__v: *const variant_HistogramUpdate_4b84) -> *const DelayedCounterUpdates_StatsCounterUpdate {
    get_2_b4cb(__v)
}

#[inline]
pub unsafe fn __generic_get_if_0_f20d(
    __v: *const variant_HistogramUpdate_4b84,
) -> *const DelayedCounterUpdates_HistogramUpdate {
    if !__v.is_null() && __holds_alternative_0_c7db(__v) {
        &raw const (*__access___variant::__get_alt_0_a82c(__v)).__value
    } else {
        std::ptr::null::<DelayedCounterUpdates_HistogramUpdate>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_0_8d96(__v: *mut variant_i32_pair_Register_ValueKind) -> *mut i32 {
    if !__v.is_null() && __holds_alternative_0_i32_pair_Register_ValueKind(*__v) {
        &raw mut (*__access___variant::__get_alt_0_87fd(__v)).__value
    } else {
        std::ptr::null_mut::<i32>()
    }
}

#[inline]
pub unsafe fn __generic_get_if_1_30b3(
    __v: *const variant_HistogramUpdate_4b84,
) -> *const DelayedCounterUpdates_TimedHistogramUpdate {
    if !__v.is_null() && __holds_alternative_1_b036(__v) {
        &raw const (*__access___variant::__get_alt_1_aae7(__v)).__value
    } else {
        std::ptr::null::<DelayedCounterUpdates_TimedHistogramUpdate>()
    }
}

#[inline]
pub unsafe fn get_if_0_i32_pair_Register_ValueKind(__v: *mut variant_i32_pair_Register_ValueKind) -> *mut i32 {
    __generic_get_if_0_8d96(__v)
}

#[inline]
pub unsafe fn get_if_0_fb57(__v: *const variant_HistogramUpdate_4b84) -> *const DelayedCounterUpdates_HistogramUpdate {
    __generic_get_if_0_f20d(__v)
}

#[inline]
pub unsafe fn get_if_1_304f(
    __v: *const variant_HistogramUpdate_4b84,
) -> *const DelayedCounterUpdates_TimedHistogramUpdate {
    __generic_get_if_1_30b3(__v)
}

#[inline]
pub unsafe fn get_if_i32_i32_pair_Register_ValueKind(__v: *mut variant_i32_pair_Register_ValueKind) -> *mut i32 {
    get_if_0_i32_pair_Register_ValueKind(__v)
}

#[inline]
pub unsafe fn get_if_HistogramUpdate_710e(
    __v: *const variant_HistogramUpdate_4b84,
) -> *const DelayedCounterUpdates_HistogramUpdate {
    get_if_0_fb57(__v)
}

#[inline]
pub unsafe fn get_if_530d(
    __v: *const variant_HistogramUpdate_4b84,
) -> *const DelayedCounterUpdates_TimedHistogramUpdate {
    get_if_1_304f(__v)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __convert_to_bool_equal_to {
    pub _empty: u8,
}

impl __convert_to_bool_equal_to {
    #[inline]
    pub unsafe fn call_monostate_ref_monostate_ref(self, __t1: monostate, __t2: monostate) -> bool {
        equal_to { _empty: 0 }.call_monostate_ref_monostate_ref(__t1, __t2)
    }

    #[inline]
    pub unsafe fn call_e899(self, __t1: BinaryOperationHint, __t2: BinaryOperationHint) -> bool {
        equal_to { _empty: 0 }.call_fef6(__t1, __t2)
    }

    #[inline]
    pub unsafe fn call_1fd5(self, __t1: CompareOperationHint, __t2: CompareOperationHint) -> bool {
        equal_to { _empty: 0 }.call_86fb(__t1, __t2)
    }
}

#[inline]
pub unsafe fn op_eq_monostate_4c9c(__lhs: *const variant_monostate_1e5d, __rhs: *const variant_monostate_1e5d) -> bool {
    if (*__lhs).index() != (*__rhs).index() {
        return false;
    }
    if (*__lhs).valueless_by_exception() {
        return true;
    }
    __visitation___variant::__visit_value_at_c3aa(
        (*__lhs).index(),
        &mut __convert_to_bool_equal_to { _empty: 0 },
        __lhs,
        __rhs,
    )
}

#[inline]
pub unsafe fn visit_Lambda_1422(__visitor: *mut hash_value_Lambda, __vs: *const variant_monostate_1e5d) -> usize {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = (*__vs).index();
    match on_1 {
        0 => __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_7edd4(
            __visitor,
            (*__access___variant::__get_alt_0_334c(__vs)).__value,
        ),
        1 => __Cr___invoke_Lambda_CompareOperationHint_ref_Lambda_ref_CompareOperationHint_ref_88_29a33(
            __visitor,
            (*__access___variant::__get_alt_1_01a8(__vs)).__value,
        ),
        2 => __Cr___invoke_Lambda_BinaryOperationHint_ref_Lambda_ref_BinaryOperationHint_ref_88_58081(
            __visitor,
            (*__access___variant::__get_alt_2_58e7(__vs)).__value,
        ),
        _ => {
            match on_1 {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr())
        }
    }
}

#[inline]
pub unsafe fn visit_Lambda_84fe(__visitor: *mut op_shl_Lambda, __vs: *const variant_monostate_1e5d) {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = (*__vs).index();
    match on_1 {
        0 => {
            __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_a67e8(
                __visitor,
                (*__access___variant::__get_alt_0_334c(__vs)).__value,
            );
        }
        1 => {
            __Cr___invoke_Lambda_CompareOperationHint_ref_Lambda_ref_CompareOperationHint_ref_88_075c7(
                __visitor,
                (*__access___variant::__get_alt_1_01a8(__vs)).__value,
            );
        }
        2 => {
            __Cr___invoke_Lambda_BinaryOperationHint_ref_Lambda_ref_BinaryOperationHint_ref_88_c91cc(
                __visitor,
                (*__access___variant::__get_alt_2_58e7(__vs)).__value,
            );
        }
        _ => {
            match on_1 {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr());
        }
    }
}

#[inline]
pub unsafe fn visit_Lambda_be21(
    __visitor: *mut JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda,
    __vs: *const variant_monostate_1e5d,
) -> bool {
    // Determine the std::variant base class on which we call index() below.
    // This is important for avoiding calling index() on a derived class.
    // Use __LINE__ to avoid hardcoding numbers that might become stale
    let on_1 = (*__vs).index();
    match on_1 {
        0 => __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_768fc(
            __visitor,
            (*__access___variant::__get_alt_0_334c(__vs)).__value,
        ),
        1 => __Cr___invoke_Lambda_CompareOperationHint_ref_Lambda_ref_CompareOperationHint_ref_88_0c3a0(
            __visitor,
            (*__access___variant::__get_alt_1_01a8(__vs)).__value,
        ),
        2 => __Cr___invoke_Lambda_BinaryOperationHint_ref_Lambda_ref_BinaryOperationHint_ref_88_91cb2(
            __visitor,
            (*__access___variant::__get_alt_2_58e7(__vs)).__value,
        ),
        _ => {
            match on_1 {
                3 => {}
                4 => {}
                5 => {}
                6 => {}
                7 => {}
                8 => {}
                9 => {}
                10 => {}
                _ => {}
            }
            __throw_bad_variant_access(c"std::visit: variant is valueless".as_ptr())
        }
    }
}
