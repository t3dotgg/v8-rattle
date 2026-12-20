//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::include::v8_context::{Context, Context_BackupIncumbentScope};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::lib::__optional::optional::{
    __Cr___optional_copy_assign_base_bbc01, __Cr___optional_destruct_base_85709,
    __Cr___optional_move_assign_base_a32dd, __Cr_optional_695cf, __optional_copy_base_BackupIncumbentScope_0,
    __optional_copy_base_TryCatch_0, __optional_move_base_BackupIncumbentScope_0,
    __optional_move_base_EntrySourceLocation_1, __optional_move_base_TryCatch_0,
    __optional_storage_base_BackupIncumbentScope, __optional_storage_base_TryCatch,
};
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::src::profiler::heap_snapshot_generator::EntrySourceLocation;
use crate::test_::cctest::copies::lib::__memory::construct_at::{__construct_at_TryCatch_c52d, __construct_at_d029};

impl __Cr___optional_destruct_base_85709<Context_BackupIncumbentScope> {
    #[inline]
    pub unsafe fn __Cr_dtor_ce9f4(this: *mut Self) {
        if (*this).__engaged_ {
            Context_BackupIncumbentScope::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_c321f(this: *mut Self) {
        if (*this).__engaged_ {
            Context_BackupIncumbentScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __Cr___optional_destruct_base_85709<TryCatch> {
    #[inline]
    pub unsafe fn __Cr_dtor_c6ba0(this: *mut Self) {
        if (*this).__engaged_ {
            TryCatch::dtor(&raw mut (*this).__val_);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reset_8a9c4(this: *mut Self) {
        if (*this).__engaged_ {
            TryCatch::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_storage_base_BackupIncumbentScope {
    #[inline]
    pub unsafe fn __Cr_dtor_9d742(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<Context_BackupIncumbentScope>::__Cr_dtor_ce9f4(
            this as *mut __Cr___optional_destruct_base_85709<Context_BackupIncumbentScope>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Local_Context_ref_Local_Context_ref_163_d6b58(
        this: *mut Self,
        __args: Local<Context>,
    ) {
        __construct_at_d029(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_TryCatch {
    #[inline]
    pub unsafe fn __Cr_dtor_a0192(this: *mut Self) {
        __Cr___optional_destruct_base_85709::<TryCatch>::__Cr_dtor_c6ba0(
            this as *mut __Cr___optional_destruct_base_85709<TryCatch>,
        );
    }

    #[inline]
    pub unsafe fn __Cr___construct_Isolate_ptr_ref_Isolate_ptr_ref_163_da0e2(this: *mut Self, __args: *mut Isolate) {
        __construct_at_TryCatch_c52d(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_copy_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_12a27(this: *mut Self) {
        __optional_storage_base_BackupIncumbentScope::__Cr_dtor_9d742(
            this as *mut __optional_storage_base_BackupIncumbentScope,
        );
    }
}

impl __optional_copy_base_TryCatch_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_d2379(this: *mut Self) {
        __optional_storage_base_TryCatch::__Cr_dtor_a0192(this as *mut __optional_storage_base_TryCatch);
    }
}

impl __optional_move_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_65a15(this: *mut Self) {
        __optional_copy_base_BackupIncumbentScope_0::__Cr_dtor_12a27(
            this as *mut __optional_copy_base_BackupIncumbentScope_0,
        );
    }
}

impl __optional_move_base_TryCatch_0 {
    #[inline]
    pub unsafe fn __Cr_dtor_c15b5(this: *mut Self) {
        __optional_copy_base_TryCatch_0::__Cr_dtor_d2379(this as *mut __optional_copy_base_TryCatch_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<Context_BackupIncumbentScope, __optional_move_base_BackupIncumbentScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_0b5fc(this: *mut Self) {
        __optional_move_base_BackupIncumbentScope_0::__Cr_dtor_65a15(
            this as *mut __optional_move_base_BackupIncumbentScope_0,
        );
    }
}

impl __Cr___optional_copy_assign_base_bbc01<TryCatch, __optional_move_base_TryCatch_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_7df4b(this: *mut Self) {
        __optional_move_base_TryCatch_0::__Cr_dtor_c15b5(this as *mut __optional_move_base_TryCatch_0);
    }
}

impl __Cr___optional_copy_assign_base_bbc01<EntrySourceLocation, __optional_move_base_EntrySourceLocation_1> {
    #[inline]
    pub unsafe fn new_in_place_t_EntrySourceLocation_ref(p1: in_place_t, p2: *const EntrySourceLocation) -> Self {
        Self {
            base: __optional_move_base_EntrySourceLocation_1::__Cr_new_in_place_t_T_38bb7(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr___optional_move_assign_base_a32dd<Context_BackupIncumbentScope, __optional_move_base_BackupIncumbentScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_eba0e(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<
            Context_BackupIncumbentScope,
            __optional_move_base_BackupIncumbentScope_0,
        >::__Cr_dtor_0b5fc(
            this as *mut __Cr___optional_copy_assign_base_bbc01<
                Context_BackupIncumbentScope,
                __optional_move_base_BackupIncumbentScope_0,
            >,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<TryCatch, __optional_move_base_TryCatch_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_27cb1(this: *mut Self) {
        __Cr___optional_copy_assign_base_bbc01::<TryCatch, __optional_move_base_TryCatch_0>::__Cr_dtor_7df4b(
            this as *mut __Cr___optional_copy_assign_base_bbc01<TryCatch, __optional_move_base_TryCatch_0>,
        );
    }
}

impl __Cr___optional_move_assign_base_a32dd<EntrySourceLocation, __optional_move_base_EntrySourceLocation_1> {
    #[inline]
    pub unsafe fn new_in_place_t_EntrySourceLocation_ref(p1: in_place_t, p2: *const EntrySourceLocation) -> Self {
        Self {
            base: __Cr___optional_copy_assign_base_bbc01::<
                EntrySourceLocation,
                __optional_move_base_EntrySourceLocation_1,
            >::new_in_place_t_EntrySourceLocation_ref(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl rt::Destroy for __Cr_optional_695cf<Context_BackupIncumbentScope, __optional_move_base_BackupIncumbentScope_0> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_optional_695cf<Context_BackupIncumbentScope, __optional_move_base_BackupIncumbentScope_0>,
    ) {
        __Cr_optional_695cf::<Context_BackupIncumbentScope, __optional_move_base_BackupIncumbentScope_0>::__Cr_dtor_3ec9f(this)
    }
}

impl __Cr_optional_695cf<Context_BackupIncumbentScope, __optional_move_base_BackupIncumbentScope_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_3ec9f(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<
            Context_BackupIncumbentScope,
            __optional_move_base_BackupIncumbentScope_0,
        >::__Cr_dtor_eba0e(
            this as *mut __Cr___optional_move_assign_base_a32dd<
                Context_BackupIncumbentScope,
                __optional_move_base_BackupIncumbentScope_0,
            >,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Local_Context_ref_0_Local_Context_ref_467_ee43c(
        this: *mut Self,
        __args: *mut Local<Context>,
    ) -> *mut Context_BackupIncumbentScope {
        __Cr___optional_destruct_base_85709::<Context_BackupIncumbentScope>::__Cr_reset_c321f(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_BackupIncumbentScope::__Cr___construct_Local_Context_ref_Local_Context_ref_163_d6b58(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_BackupIncumbentScope::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl rt::Destroy for __Cr_optional_695cf<TryCatch, __optional_move_base_TryCatch_0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_optional_695cf<TryCatch, __optional_move_base_TryCatch_0>) {
        __Cr_optional_695cf::<TryCatch, __optional_move_base_TryCatch_0>::__Cr_dtor_32897(this)
    }
}

impl __Cr_optional_695cf<TryCatch, __optional_move_base_TryCatch_0> {
    #[inline]
    pub unsafe fn __Cr_dtor_32897(this: *mut Self) {
        __Cr___optional_move_assign_base_a32dd::<TryCatch, __optional_move_base_TryCatch_0>::__Cr_dtor_27cb1(
            this as *mut __Cr___optional_move_assign_base_a32dd<TryCatch, __optional_move_base_TryCatch_0>,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Isolate_ptr_ref_0_Isolate_ptr_ref_467_6ea76(
        this: *mut Self,
        __args: *mut *mut Isolate,
    ) -> *mut TryCatch {
        __Cr___optional_destruct_base_85709::<TryCatch>::__Cr_reset_8a9c4(
            &raw mut (*this).base.base.base.base.base.base,
        );
        __optional_storage_base_TryCatch::__Cr___construct_Isolate_ptr_ref_Isolate_ptr_ref_163_da0e2(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_TryCatch::__Cr___get_724cd(&raw mut (*this).base.base.base.base.base)
    }
}

impl __Cr_optional_695cf<EntrySourceLocation, __optional_move_base_EntrySourceLocation_1> {
    #[inline]
    pub unsafe fn new_EntrySourceLocation_ref_0(__v: *const EntrySourceLocation) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_a32dd::<
                EntrySourceLocation,
                __optional_move_base_EntrySourceLocation_1,
            >::new_in_place_t_EntrySourceLocation_ref(in_place, __v),
            _of: std::marker::PhantomData,
        }
    }
}
