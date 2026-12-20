//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_locker::Locker;
use crate::lib::__optional::optional::{
    __Cr___optional_copy_assign_base_bbc01, __Cr___optional_destruct_base_85709,
    __Cr___optional_move_assign_base_a32dd, __Cr_optional_15d95, __Cr_optional_695cf,
    __optional_copy_base_ExecutionResult_0, __optional_copy_base_Locker_0,
    __optional_copy_base_WasmCompilationResult_0, __optional_copy_base_ofstream_0,
    __optional_move_base_ExecutionResult_0, __optional_move_base_Locker_0,
    __optional_move_base_WasmCompilationResult_0, __optional_move_base_ofstream_0,
    __optional_storage_base_ElementOfImplCorpusType, __optional_storage_base_ExecutionResult,
    __optional_storage_base_Locker, __optional_storage_base_WasmCompilationResult, __optional_storage_base_ofstream,
};
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::fstream::ofstream;
use crate::src::copies::lib::__memory::construct_at::__construct_at_b4c9;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::test_::common::copies::lib::__memory::construct_at::{
    __construct_at_Locker_Isolate_ptr_Locker_ptr, __construct_at_ofstream_856b,
};
use crate::test_::common::wasm::fuzzer_common::ExecutionResult;

impl __Cr___optional_destruct_base_85709<ofstream> {
    #[inline]
    pub unsafe fn __Cr_dtor_035d7(this: *mut Self) {
        if (*this).__engaged_ {
            ofstream::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_f659c(this: *mut Self) {
        if (*this).__engaged_ {
            ofstream::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<Locker> {
    #[inline]
    pub unsafe fn __Cr_dtor_e72ea(this: *mut Self) {
        if (*this).__engaged_ {
            Locker::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_cb8c6(this: *mut Self) {
        if (*this).__engaged_ {
            Locker::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<WasmCompilationResult> {
    #[inline]
    pub unsafe fn __Cr_dtor_9a147(this: *mut Self) {
        if (*this).__engaged_ {
            WasmCompilationResult::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_ef5c5(this: *mut Self) {
        if (*this).__engaged_ {
            WasmCompilationResult::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<ExecutionResult> {
    #[inline]
    pub unsafe fn __Cr_dtor_92cfc(this: *mut Self) {
        if (*this).__engaged_ {
            ExecutionResult::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn new_ExecutionResult(p1: in_place_t, __args: *mut ExecutionResult) -> Self {
        Self { __val_: ExecutionResult::new(__args), __engaged_: true }
    }
}

impl __optional_storage_base_ofstream {
    #[inline]
    pub unsafe fn __Cr_dtor_b9289(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<ofstream>::__Cr_dtor_035d7(
            this as *mut __Cr___optional_destruct_base_85709<ofstream>,
        );
    }

    #[inline]
    pub unsafe fn __construct_i8_ptr_ref_u32(this: *mut Self, __args: *const i8, __args_2: u32) {
        __construct_at_ofstream_856b(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_Locker {
    #[inline]
    pub unsafe fn __Cr_dtor_89968(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<Locker>::__Cr_dtor_e72ea(
            this as *mut __Cr___optional_destruct_base_85709<Locker>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Isolate_ptr_Isolate_ptr_ref_163_050c6(this: *mut Self, __args: *mut Isolate) {
        __construct_at_Locker_Isolate_ptr_Locker_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_WasmCompilationResult {
    #[inline]
    pub unsafe fn __Cr_dtor_d4407(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<WasmCompilationResult>::__Cr_dtor_9a147(
            this as *mut __Cr___optional_destruct_base_85709<WasmCompilationResult>,
        );
    }

    #[inline]
    pub unsafe fn __construct_WasmCompilationResult(this: *mut Self, __args: *mut WasmCompilationResult) {
        __construct_at_b4c9(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_ExecutionResult {
    #[inline]
    pub unsafe fn new_in_place_t_ExecutionResult_ref(p1: in_place_t, p2: *mut ExecutionResult) -> Self {
        Self {
            base: __Cr___optional_destruct_base_85709::<ExecutionResult>::new_ExecutionResult(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_84b49(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<ExecutionResult>::__Cr_dtor_92cfc(
            this as *mut __Cr___optional_destruct_base_85709<ExecutionResult>,
        );
    }
}

impl __optional_copy_base_ofstream_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_90595(this: *mut Self) {
        __optional_storage_base_ofstream::__Cr_dtor_b9289(this as *mut __optional_storage_base_ofstream);
    }
}

impl __optional_copy_base_Locker_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_7609c(this: *mut Self) {
        __optional_storage_base_Locker::__Cr_dtor_89968(this as *mut __optional_storage_base_Locker);
    }
}

impl __optional_copy_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_95e22(this: *mut Self) {
        __optional_storage_base_WasmCompilationResult::__Cr_dtor_d4407(
            this as *mut __optional_storage_base_WasmCompilationResult,
        );
    }
}

impl __optional_copy_base_ExecutionResult_0 {
    #[inline]
    pub unsafe fn new_in_place_t_ExecutionResult_ref(p1: in_place_t, p2: *mut ExecutionResult) -> Self {
        Self {
            base: __optional_storage_base_ExecutionResult::new_in_place_t_ExecutionResult_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d4984(this: *mut Self) {
        __optional_storage_base_ExecutionResult::__Cr_dtor_84b49(this as *mut __optional_storage_base_ExecutionResult);
    }
}

impl __optional_move_base_ofstream_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_8cc2d(this: *mut Self) {
        __optional_copy_base_ofstream_0::__Cr_dtor_90595(this as *mut __optional_copy_base_ofstream_0);
    }
}

impl __optional_move_base_Locker_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_e0d7c(this: *mut Self) {
        __optional_copy_base_Locker_0::__Cr_dtor_7609c(this as *mut __optional_copy_base_Locker_0);
    }
}

impl __optional_move_base_WasmCompilationResult_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_0a084(this: *mut Self) {
        __optional_copy_base_WasmCompilationResult_0::__Cr_dtor_95e22(
            this as *mut __optional_copy_base_WasmCompilationResult_0,
        );
    }
}

impl __optional_move_base_ExecutionResult_0 {
    #[inline]
    pub unsafe fn new_in_place_t_ExecutionResult_ref(p1: in_place_t, p2: *mut ExecutionResult) -> Self {
        Self {
            base: __optional_copy_base_ExecutionResult_0::new_in_place_t_ExecutionResult_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7e04a(this: *mut Self) {
        __optional_copy_base_ExecutionResult_0::__Cr_dtor_d4984(this as *mut __optional_copy_base_ExecutionResult_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<ofstream, __optional_move_base_ofstream_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_dce7d(this: *mut Self) {
        __optional_move_base_ofstream_0::__Cr_dtor_8cc2d(this as *mut __optional_move_base_ofstream_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<Locker, __optional_move_base_Locker_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_4b486(this: *mut Self) {
        __optional_move_base_Locker_0::__Cr_dtor_e0d7c(this as *mut __optional_move_base_Locker_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<WasmCompilationResult, __optional_move_base_WasmCompilationResult_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_3ccc5(this: *mut Self) {
        __optional_move_base_WasmCompilationResult_0::__Cr_dtor_0a084(
            this as *mut __optional_move_base_WasmCompilationResult_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<ExecutionResult, __optional_move_base_ExecutionResult_0> {
    #[inline]
    pub unsafe fn new_in_place_t_ExecutionResult_ref(p1: in_place_t, p2: *mut ExecutionResult) -> Self {
        Self {
            base: __optional_move_base_ExecutionResult_0::new_in_place_t_ExecutionResult_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c4a28(this: *mut Self) {
        __optional_move_base_ExecutionResult_0::__Cr_dtor_7e04a(this as *mut __optional_move_base_ExecutionResult_0);
    }
}

impl __Cr___optional_move_assign_base_a32dd<ofstream, __optional_move_base_ofstream_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_91433(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<ofstream, __optional_move_base_ofstream_0>::__Cr_dtor_dce7d(
            this as *mut __Cr___optional_copy_assign_base_bbc01<ofstream, __optional_move_base_ofstream_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<Locker, __optional_move_base_Locker_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_8d888(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<Locker, __optional_move_base_Locker_0>::__Cr_dtor_4b486(
            this as *mut __Cr___optional_copy_assign_base_bbc01<Locker, __optional_move_base_Locker_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<WasmCompilationResult, __optional_move_base_WasmCompilationResult_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_4fcac(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<WasmCompilationResult, __optional_move_base_WasmCompilationResult_0>::__Cr_dtor_3ccc5(this as *mut __Cr___optional_copy_assign_base_bbc01<WasmCompilationResult, __optional_move_base_WasmCompilationResult_0>);
    }
}

impl __Cr___optional_move_assign_base_a32dd<ExecutionResult, __optional_move_base_ExecutionResult_0> {
    #[inline]
    pub unsafe fn new_in_place_t_ExecutionResult_ref(p1: in_place_t, p2: *mut ExecutionResult) -> Self {
        Self { base: __Cr___optional_copy_assign_base_bbc01::<ExecutionResult, __optional_move_base_ExecutionResult_0>::new_in_place_t_ExecutionResult_ref(p1, p2), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_01a21(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<ExecutionResult, __optional_move_base_ExecutionResult_0>::__Cr_dtor_c4a28(this as *mut __Cr___optional_copy_assign_base_bbc01<ExecutionResult, __optional_move_base_ExecutionResult_0>);
    }
}

impl __Cr_optional_695cf<ofstream, __optional_move_base_ofstream_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_40c7b(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<ofstream, __optional_move_base_ofstream_0>::__Cr_dtor_91433(
            this as *mut __Cr___optional_move_assign_base_a32dd<ofstream, __optional_move_base_ofstream_0>,
        );
    }

    #[inline]
    pub unsafe fn emplace_i8_ptr_ref_u32_0(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut u32,
    ) -> *mut ofstream {
        __Cr___optional_destruct_base_85709::<ofstream>::__Cr_reset_f659c(
            this as *mut __Cr___optional_destruct_base_85709<ofstream>,
        );
        __optional_storage_base_ofstream::__construct_i8_ptr_ref_u32(
            this as *mut __optional_storage_base_ofstream,
            *__args,
            *__args_2,
        );
        __optional_storage_base_ofstream::__Cr___get_724cd(this as *mut __optional_storage_base_ofstream)
    }
}

impl __Cr_optional_695cf<Locker, __optional_move_base_Locker_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_62aea(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<Locker, __optional_move_base_Locker_0>::__Cr_dtor_8d888(
            this as *mut __Cr___optional_move_assign_base_a32dd<Locker, __optional_move_base_Locker_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Isolate_ptr_0_Isolate_ptr_ref_467_a494b(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut Locker {
        __Cr___optional_destruct_base_85709::<Locker>::__Cr_reset_cb8c6(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_Locker::__Cr___construct_Isolate_ptr_Isolate_ptr_ref_163_050c6(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_Locker::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<WasmCompilationResult, __optional_move_base_WasmCompilationResult_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<WasmCompilationResult, __optional_move_base_WasmCompilationResult_0>,
    ) {
        __Cr_optional_695cf::<WasmCompilationResult, __optional_move_base_WasmCompilationResult_0>::__Cr_dtor_49e51(
            this,
        )
    }
}

impl __Cr_optional_695cf<WasmCompilationResult, __optional_move_base_WasmCompilationResult_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_49e51(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<WasmCompilationResult, __optional_move_base_WasmCompilationResult_0>::__Cr_dtor_4fcac(this as *mut __Cr___optional_move_assign_base_a32dd<WasmCompilationResult, __optional_move_base_WasmCompilationResult_0>);
    }

    #[inline]
    pub unsafe fn emplace_WasmCompilationResult_0(
        this: *mut Self,
        __args: *mut WasmCompilationResult,
    ) -> *mut WasmCompilationResult {
        __Cr___optional_destruct_base_85709::<WasmCompilationResult>::__Cr_reset_ef5c5(
            this as *mut __Cr___optional_destruct_base_85709<WasmCompilationResult>,
        );
        __optional_storage_base_WasmCompilationResult::__construct_WasmCompilationResult(
            this as *mut __optional_storage_base_WasmCompilationResult,
            __args,
        );
        __optional_storage_base_WasmCompilationResult::__Cr___get_724cd(
            this as *mut __optional_storage_base_WasmCompilationResult,
        )
    }
}

impl rt::Destroy for __Cr_optional_695cf<ExecutionResult, __optional_move_base_ExecutionResult_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<ExecutionResult, __optional_move_base_ExecutionResult_0>) {
        __Cr_optional_695cf::<ExecutionResult, __optional_move_base_ExecutionResult_0>::__Cr_dtor_5d896(this)
    }
}

impl __Cr_optional_695cf<ExecutionResult, __optional_move_base_ExecutionResult_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_5d896(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<ExecutionResult, __optional_move_base_ExecutionResult_0>::__Cr_dtor_01a21(this as *mut __Cr___optional_move_assign_base_a32dd<ExecutionResult, __optional_move_base_ExecutionResult_0>);
    }

    #[inline]
    pub unsafe fn new_ExecutionResult_0(__v: *mut ExecutionResult) -> Self {
        Self { base: __Cr___optional_move_assign_base_a32dd::<ExecutionResult, __optional_move_base_ExecutionResult_0>::new_in_place_t_ExecutionResult_ref(in_place, __v), _of: std::marker::PhantomData }
    }
}

impl __Cr_optional_15d95<usize> {
    #[inline]
    pub unsafe fn value_or_u32_ref(this: *mut Self, __v: *const u32) -> usize {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_ElementOfImplCorpusType::__Cr___get_96e0b(
                &raw mut (*this).base.base.base.base.base,
            )
        } else {
            *__v as usize
        }
    }
}
